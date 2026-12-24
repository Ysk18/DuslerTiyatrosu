//! Profile photo rules (FR-07.4, SEC-PROF-06): the file type comes from the file's first bytes,
//! never from its name or `Content-Type`; size and dimensions are limited; metadata that can
//! carry personal data (EXIF with the GPS position, XMP, text comments) is removed before the
//! photo is stored, and a JPEG is cut at the end of its image, so nothing appended after it
//! (motion-photo clips, MPF images) is stored (SR-38). Pure byte handling: nothing is decoded, so
//! a crafted image cannot make the server allocate a huge bitmap. Without re-encoding, the kept
//! segments and the scan data can still carry arbitrary bytes; `nosniff` and `CSP: sandbox` on
//! the photo route contain those.

use kernel::AppError;

/// Largest photo accepted (FR-07.4).
pub const PHOTO_MAX_BYTES: usize = 5 * 1024 * 1024;

/// Longest side in pixels. Apps crop and compress to a few hundred pixels (NFR-16); the limit
/// keeps a small file from decoding into a huge bitmap in other users' apps (an "image bomb").
///
/// Provisional — to be reconsidered later.
pub const PHOTO_MAX_SIDE: u32 = 4096;

/// The accepted formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhotoFormat {
    Jpeg,
    Png,
    Webp,
}

impl PhotoFormat {
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
        }
    }
}

/// A checked photo, ready to store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedPhoto {
    pub format: PhotoFormat,
    pub width: u32,
    pub height: u32,
    /// The file without its metadata.
    pub bytes: Vec<u8>,
}

pub fn too_large() -> AppError {
    AppError::Validation("This photo is over 5 MB. Choose a smaller one.".to_owned())
}

fn unsupported() -> AppError {
    AppError::Validation("Use a JPEG, PNG or WebP image.".to_owned())
}

fn unreadable() -> AppError {
    AppError::Validation("Couldn't read this image. Use a JPEG, PNG or WebP image.".to_owned())
}

fn animated() -> AppError {
    AppError::Validation(
        "Animated images aren't supported. Use a still JPEG, PNG or WebP image.".to_owned(),
    )
}

fn too_many_pixels() -> AppError {
    AppError::Validation(format!(
        "This photo is larger than {PHOTO_MAX_SIDE} × {PHOTO_MAX_SIDE} pixels. Choose a smaller one."
    ))
}

/// Checks an uploaded photo and returns it without metadata.
///
/// `Validation` when the file is over 5 MB, not a JPEG, PNG or WebP (judged by its bytes), broken
/// or without a size, animated, or larger than [`PHOTO_MAX_SIDE`] on a side; the three cases a
/// user can fix differently have different texts (BG-PROF-07).
pub fn check_photo(bytes: &[u8]) -> Result<CheckedPhoto, AppError> {
    if bytes.len() > PHOTO_MAX_BYTES {
        return Err(too_large());
    }
    let (format, cleaned) = if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        (PhotoFormat::Jpeg, jpeg(bytes))
    } else if bytes.starts_with(PNG_SIGNATURE) {
        (PhotoFormat::Png, png(bytes))
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        (PhotoFormat::Webp, webp(bytes))
    } else {
        return Err(unsupported());
    };
    let Cleaned {
        width,
        height,
        bytes,
    } = cleaned.map_err(|refusal| match refusal {
        Refusal::Broken => unreadable(),
        Refusal::Animated => animated(),
    })?;
    if width == 0 || height == 0 {
        return Err(unreadable());
    }
    if width > PHOTO_MAX_SIDE || height > PHOTO_MAX_SIDE {
        return Err(too_many_pixels());
    }
    Ok(CheckedPhoto {
        format,
        width,
        height,
        bytes,
    })
}

/// Why a file of a known type was refused (BG-PROF-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    /// Cut off, broken structure, or no image size.
    Broken,
    /// An animated PNG or WebP.
    Animated,
}

/// A missing byte or field is a broken file.
trait OrBroken<T> {
    fn broken(self) -> Result<T, Refusal>;
}

impl<T> OrBroken<T> for Option<T> {
    fn broken(self) -> Result<T, Refusal> {
        self.ok_or(Refusal::Broken)
    }
}

struct Cleaned {
    width: u32,
    height: u32,
    bytes: Vec<u8>,
}

fn be16(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_be_bytes(
        bytes.get(at..at + 2)?.try_into().ok()?,
    )))
}

fn be32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn le24(bytes: &[u8], at: usize) -> Option<u32> {
    let b = bytes.get(at..at + 3)?;
    Some(u32::from(b[0]) | u32::from(b[1]) << 8 | u32::from(b[2]) << 16)
}

fn le32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

// ---- JPEG -------------------------------------------------------------------------------------

/// Segments kept in a JPEG, before and between scans: only those decoders need. Frame headers,
/// Huffman, arithmetic and quantization tables, the restart interval, APP0 (JFIF), an ICC colour
/// profile in APP2 and APP14 (Adobe colour transform). All others are dropped: EXIF with GPS and
/// XMP (APP1), an MPF index pointing at hidden images (APP2), comments, reserved markers. The
/// scan header is handled by the walk itself.
fn jpeg_keeps(marker: u8, segment: &[u8]) -> bool {
    match marker {
        0xE2 => segment
            .get(4..)
            .is_some_and(|data| data.starts_with(b"ICC_PROFILE\0")),
        0xC4 | 0xCC | 0xDB | 0xDD | 0xE0 | 0xEE => true,
        _ => jpeg_is_frame(marker),
    }
}

/// Copies the entropy-coded data of a scan starting at `at` and returns where the next marker
/// starts. A stuffed `FF 00` and restart markers (`RSTn`) are data; fill bytes (`FF FF`) before a
/// marker are left out. `None` when the file ends inside the scan.
fn jpeg_scan_data(bytes: &[u8], mut at: usize, out: &mut Vec<u8>) -> Option<usize> {
    loop {
        let start = at;
        while *bytes.get(at)? != 0xFF {
            at += 1;
        }
        out.extend_from_slice(&bytes[start..at]);
        let mut next = at + 1;
        while *bytes.get(next)? == 0xFF {
            next += 1;
        }
        match bytes[next] {
            0x00 | 0xD0..=0xD7 => {
                out.extend_from_slice(&[0xFF, bytes[next]]);
                at = next + 1;
            }
            // A marker: its fill bytes are dropped, the segment loop reads it from its last FF.
            _ => return Some(next - 1),
        }
    }
}

/// Start-of-frame markers, which carry the dimensions (not DHT `C4`, JPG `C8`, DAC `CC`).
fn jpeg_is_frame(marker: u8) -> bool {
    matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC)
}

/// Walks the whole file, segments and scans alike, and stops at the EOI that ends the image:
/// whatever follows it (a motion-photo clip, MPF images, appended bytes) is left out.
fn jpeg(bytes: &[u8]) -> Result<Cleaned, Refusal> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(&bytes[..2]);
    let mut at = 2;
    let mut size = None;
    let mut scanned = false;
    loop {
        if *bytes.get(at).broken()? != 0xFF {
            return Err(Refusal::Broken);
        }
        // Fill bytes: any number of 0xFF before a marker.
        while *bytes.get(at + 1).broken()? == 0xFF {
            at += 1;
        }
        let marker = *bytes.get(at + 1).broken()?;
        if matches!(marker, 0xD0..=0xD7 | 0x01) {
            out.extend_from_slice(&bytes[at..at + 2]);
            at += 2;
            continue;
        }
        if marker == 0xD9 {
            // End of image; without scan data a broken file.
            if !scanned {
                return Err(Refusal::Broken);
            }
            let (width, height) = size.broken()?;
            out.extend_from_slice(&[0xFF, 0xD9]);
            return Ok(Cleaned {
                width,
                height,
                bytes: out,
            });
        }
        let length = be16(bytes, at + 2).broken()? as usize;
        if length < 2 {
            return Err(Refusal::Broken);
        }
        let end = at + 2 + length;
        let segment = bytes.get(at..end).broken()?;
        if jpeg_is_frame(marker) {
            // One frame per image: decoders allocate for the first header, so a second one (also
            // between scans) must not replace its size.
            if size.is_some() {
                return Err(Refusal::Broken);
            }
            // Read from the segment, so a short header cannot take its size from the next one.
            let height = be16(segment, 5).broken()?;
            let width = be16(segment, 7).broken()?;
            size = Some((width, height));
        }
        if marker == 0xDA {
            // Start of scan: its header, then the compressed data up to the next marker.
            size.broken()?;
            out.extend_from_slice(segment);
            at = jpeg_scan_data(bytes, end, &mut out).broken()?;
            scanned = true;
            continue;
        }
        if jpeg_keeps(marker, segment) {
            out.extend_from_slice(segment);
        }
        at = end;
    }
}

// ---- PNG --------------------------------------------------------------------------------------

const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Chunks dropped from a PNG: text (which can hold anything), EXIF and the modification time.
const PNG_DROPS: [&[u8; 4]; 5] = [b"tEXt", b"zTXt", b"iTXt", b"eXIf", b"tIME"];

fn png(bytes: &[u8]) -> Result<Cleaned, Refusal> {
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(PNG_SIGNATURE);
    let mut at = PNG_SIGNATURE.len();
    let mut size = None;
    loop {
        let length = be32(bytes, at).broken()? as usize;
        let kind: &[u8] = bytes.get(at + 4..at + 8).broken()?;
        // Length, type, data, CRC.
        let end = at.checked_add(12).broken()?.checked_add(length).broken()?;
        let chunk = bytes.get(at..end).broken()?;
        if size.is_none() {
            if kind != b"IHDR" {
                return Err(Refusal::Broken);
            }
            size = Some((
                be32(bytes, at + 8).broken()?,
                be32(bytes, at + 12).broken()?,
            ));
        }
        if kind == b"acTL" {
            // An animated PNG (not supported yet).
            return Err(Refusal::Animated);
        }
        if !PNG_DROPS.iter().any(|drop| kind == drop.as_slice()) {
            out.extend_from_slice(chunk);
        }
        at = end;
        if kind == b"IEND" {
            let (width, height) = size.broken()?;
            return Ok(Cleaned {
                width,
                height,
                bytes: out,
            });
        }
    }
}

// ---- WebP -------------------------------------------------------------------------------------

/// VP8X flags: bit 1 animation, bit 2 XMP, bit 3 EXIF.
const WEBP_ANIMATION: u8 = 0x02;
const WEBP_XMP: u8 = 0x04;
const WEBP_EXIF: u8 = 0x08;

fn webp(bytes: &[u8]) -> Result<Cleaned, Refusal> {
    let riff_end = (le32(bytes, 4).broken()? as usize)
        .checked_add(8)
        .broken()?;
    let body = bytes.get(12..riff_end).broken()?;
    let mut chunks = Vec::new();
    // The VP8X canvas, and the size in the VP8/VP8L frame header: both must agree.
    let mut canvas = None;
    let mut size = None;
    let mut at = 0;
    while at < body.len() {
        let kind: &[u8] = body.get(at..at + 4).broken()?;
        let length = le32(body, at + 4).broken()? as usize;
        // Chunks are padded to an even length.
        let end = (at + 8)
            .checked_add(length)
            .broken()?
            .checked_add(length % 2)
            .broken()?;
        let data = body.get(at + 8..at + 8 + length).broken()?;
        let mut chunk = body.get(at..end.min(body.len())).broken()?.to_vec();
        match kind {
            b"VP8X" => {
                let flags = *data.first().broken()?;
                if flags & WEBP_ANIMATION != 0 {
                    return Err(Refusal::Animated);
                }
                canvas = Some((le24(data, 4).broken()? + 1, le24(data, 7).broken()? + 1));
                chunk[8] = flags & !(WEBP_XMP | WEBP_EXIF);
            }
            b"VP8 " => {
                // Frame tag (3 bytes), start code 9D 01 2A, then 14-bit width and height.
                if data.get(3..6).broken()? != [0x9D, 0x01, 0x2A] {
                    return Err(Refusal::Broken);
                }
                let frame = (
                    u32::from(u16::from_le_bytes(
                        data.get(6..8).broken()?.try_into().ok().broken()?,
                    )) & 0x3FFF,
                    u32::from(u16::from_le_bytes(
                        data.get(8..10).broken()?.try_into().ok().broken()?,
                    )) & 0x3FFF,
                );
                if size.replace(frame).is_some_and(|other| other != frame) {
                    return Err(Refusal::Broken);
                }
            }
            b"VP8L" => {
                if *data.first().broken()? != 0x2F {
                    return Err(Refusal::Broken);
                }
                let bits = le32(data, 1).broken()?;
                let frame = ((bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1);
                if size.replace(frame).is_some_and(|other| other != frame) {
                    return Err(Refusal::Broken);
                }
            }
            b"ANIM" | b"ANMF" => return Err(Refusal::Animated),
            _ => {}
        }
        if kind != b"EXIF" && kind != b"XMP " {
            chunks.push(chunk);
        }
        at = end;
    }
    // The frame carries the size decoders use; a canvas without one, or of another size, is
    // broken (a small canvas must not hide a frame over the pixel limit).
    let (width, height) = size.broken()?;
    if canvas.is_some_and(|canvas| canvas != (width, height)) {
        return Err(Refusal::Broken);
    }
    let body_len: usize = chunks.iter().map(Vec::len).sum();
    let mut out = Vec::with_capacity(12 + body_len);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&u32::try_from(4 + body_len).ok().broken()?.to_le_bytes());
    out.extend_from_slice(b"WEBP");
    for chunk in chunks {
        out.extend_from_slice(&chunk);
    }
    Ok(Cleaned {
        width,
        height,
        bytes: out,
    })
}

/// Small hand-made files for tests (also `services/api`): valid structure, not real pictures.
#[doc(hidden)]
pub mod samples {
    fn png_chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut chunk = (data.len() as u32).to_be_bytes().to_vec();
        chunk.extend_from_slice(kind);
        chunk.extend_from_slice(data);
        // The CRC is not checked by the server.
        chunk.extend_from_slice(&[0, 0, 0, 0]);
        chunk
    }

    /// A PNG of `width` × `height` with a text chunk holding `secret`.
    pub fn png(width: u32, height: u32, secret: &str) -> Vec<u8> {
        let mut ihdr = width.to_be_bytes().to_vec();
        ihdr.extend_from_slice(&height.to_be_bytes());
        ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
        let mut file = super::PNG_SIGNATURE.to_vec();
        file.extend(png_chunk(b"IHDR", &ihdr));
        file.extend(png_chunk(b"tEXt", format!("Comment\0{secret}").as_bytes()));
        file.extend(png_chunk(b"IDAT", &[0x78, 0x9C, 0x63, 0, 0, 0, 1, 0, 1]));
        file.extend(png_chunk(b"IEND", &[]));
        file
    }

    /// A JPEG of `width` × `height` with an EXIF segment holding `secret`.
    pub fn jpeg(width: u16, height: u16, secret: &str) -> Vec<u8> {
        let mut file = vec![0xFF, 0xD8];
        // APP0 JFIF.
        file.extend_from_slice(&[0xFF, 0xE0, 0, 16]);
        file.extend_from_slice(b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
        // APP1 EXIF.
        let exif = format!("Exif\0\0GPS {secret}");
        file.extend_from_slice(&[0xFF, 0xE1]);
        file.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
        file.extend_from_slice(exif.as_bytes());
        // SOF0: precision, height, width, one component.
        file.extend_from_slice(&[0xFF, 0xC0, 0, 11, 8]);
        file.extend_from_slice(&height.to_be_bytes());
        file.extend_from_slice(&width.to_be_bytes());
        file.extend_from_slice(&[1, 1, 0x11, 0]);
        // SOS, a little scan data, EOI.
        file.extend_from_slice(&[0xFF, 0xDA, 0, 8, 1, 1, 0, 0, 0x3F, 0]);
        file.extend_from_slice(&[0x12, 0x34, 0xFF, 0x00, 0x56, 0xFF, 0xD9]);
        file
    }

    /// An extended WebP (`VP8X`) of `width` × `height` with an EXIF chunk holding `secret`.
    pub fn webp(width: u32, height: u32, secret: &str) -> Vec<u8> {
        fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
            let mut chunk = kind.to_vec();
            chunk.extend_from_slice(&(data.len() as u32).to_le_bytes());
            chunk.extend_from_slice(data);
            if data.len() % 2 == 1 {
                chunk.push(0);
            }
            chunk
        }
        let mut vp8x = vec![super::WEBP_EXIF, 0, 0, 0];
        vp8x.extend_from_slice(&(width - 1).to_le_bytes()[..3]);
        vp8x.extend_from_slice(&(height - 1).to_le_bytes()[..3]);
        let bits = (width - 1) | (height - 1) << 14;
        let mut vp8l = vec![0x2F];
        vp8l.extend_from_slice(&bits.to_le_bytes());
        vp8l.extend_from_slice(&[0, 0, 0]);
        let mut body = b"WEBP".to_vec();
        body.extend(chunk(b"VP8X", &vp8x));
        body.extend(chunk(b"VP8L", &vp8l));
        body.extend(chunk(b"EXIF", format!("GPS {secret}").as_bytes()));
        let mut file = b"RIFF".to_vec();
        file.extend_from_slice(&(body.len() as u32).to_le_bytes());
        file.extend(body);
        file
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contains(haystack: &[u8], needle: &str) -> bool {
        haystack
            .windows(needle.len())
            .any(|window| window == needle.as_bytes())
    }

    /// BG-PROF-07 (UI-172): the right type that cannot be read, and an animated file, each get
    /// their own refusal; a wrong type keeps "Use a JPEG, PNG or WebP image.".
    const UNREADABLE: &str = "Couldn't read this image. Use a JPEG, PNG or WebP image.";
    const ANIMATED: &str = "Animated images aren't supported. Use a still JPEG, PNG or WebP image.";

    fn refused(bytes: &[u8]) -> String {
        match check_photo(bytes) {
            Err(AppError::Validation(reason)) => reason,
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    #[test]
    fn each_format_is_known_by_its_bytes_with_its_size_and_without_metadata() {
        let cases = [
            (samples::jpeg(640, 480, "41.0N"), PhotoFormat::Jpeg),
            (samples::png(640, 480, "41.0N"), PhotoFormat::Png),
            (samples::webp(640, 480, "41.0N"), PhotoFormat::Webp),
        ];
        for (file, format) in cases {
            assert!(contains(&file, "41.0N"));
            let photo = check_photo(&file).unwrap();
            assert_eq!(photo.format, format);
            assert_eq!((photo.width, photo.height), (640, 480), "{format:?}");
            assert!(
                !contains(&photo.bytes, "41.0N"),
                "{format:?} keeps metadata"
            );
            assert!(photo.bytes.len() < file.len());
            // Checking the cleaned file again changes nothing.
            assert_eq!(check_photo(&photo.bytes).unwrap().bytes, photo.bytes);
        }
    }

    #[test]
    fn a_cleaned_jpeg_keeps_its_jfif_header_and_scan_data() {
        let photo = check_photo(&samples::jpeg(10, 10, "x")).unwrap();
        assert!(contains(&photo.bytes, "JFIF"));
        assert!(
            photo
                .bytes
                .ends_with(&[0x12, 0x34, 0xFF, 0x00, 0x56, 0xFF, 0xD9])
        );
    }

    #[test]
    fn a_cleaned_webp_has_a_correct_riff_size_and_no_exif_flag() {
        let photo = check_photo(&samples::webp(10, 10, "x")).unwrap();
        let riff = u32::from_le_bytes(photo.bytes[4..8].try_into().unwrap()) as usize;
        assert_eq!(riff + 8, photo.bytes.len());
        // The VP8X flags byte follows "RIFF", size, "WEBP", "VP8X", chunk size.
        assert_eq!(photo.bytes[20] & WEBP_EXIF, 0);
    }

    #[test]
    fn other_types_are_refused_whatever_their_name() {
        for file in [
            b"GIF89a\x01\x00\x01\x00".to_vec(),
            b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
            b"%PDF-1.7".to_vec(),
            Vec::new(),
        ] {
            assert_eq!(refused(&file), "Use a JPEG, PNG or WebP image.");
        }
    }

    #[test]
    fn a_broken_or_cut_off_file_is_refused() {
        for file in [
            samples::png(10, 10, "x"),
            samples::jpeg(10, 10, "x"),
            samples::webp(10, 10, "x"),
        ] {
            for cut in [file.len() / 2, 14, 20] {
                assert_eq!(refused(&file[..cut]), UNREADABLE);
            }
        }
        // A PNG whose first chunk is not IHDR.
        let mut png = samples::png(10, 10, "x");
        png[12..16].copy_from_slice(b"IDAT");
        assert_eq!(refused(&png), UNREADABLE);
    }

    #[test]
    fn a_file_over_5_mb_is_refused() {
        let mut file = samples::png(10, 10, "x");
        file.resize(PHOTO_MAX_BYTES + 1, 0);
        assert_eq!(
            refused(&file),
            "This photo is over 5 MB. Choose a smaller one."
        );
    }

    #[test]
    fn a_photo_larger_than_the_limit_or_empty_is_refused() {
        assert!(refused(&samples::png(PHOTO_MAX_SIDE + 1, 10, "x")).contains("larger than"));
        assert!(refused(&samples::jpeg(10, 60_000, "x")).contains("larger than"));
        assert!(refused(&samples::webp(PHOTO_MAX_SIDE + 1, 1, "x")).contains("larger than"));
        assert_eq!(refused(&samples::png(0, 10, "x")), UNREADABLE);
        assert!(check_photo(&samples::png(PHOTO_MAX_SIDE, PHOTO_MAX_SIDE, "x")).is_ok());
    }

    /// A JPEG segment: marker, big-endian length (with itself), data.
    fn segment(marker: u8, data: &[u8]) -> Vec<u8> {
        let mut out = vec![0xFF, marker];
        out.extend_from_slice(&((data.len() + 2) as u16).to_be_bytes());
        out.extend_from_slice(data);
        out
    }

    /// A progressive-style JPEG: two scans with `between` in the middle and `trailer` after EOI.
    fn two_scan_jpeg(between: &[u8], trailer: &[u8]) -> Vec<u8> {
        let mut file = vec![0xFF, 0xD8];
        file.extend(segment(0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0"));
        file.extend(segment(0xC2, &[8, 0, 10, 0, 10, 1, 1, 0x11, 0]));
        file.extend(segment(0xDA, &[1, 1, 0, 0, 0x3F, 0]));
        // Scan data with a stuffed FF00 followed by D9, a restart marker and fill bytes.
        file.extend_from_slice(&[0x11, 0xFF, 0x00, 0xD9, 0x22, 0xFF, 0xD0, 0x33, 0xFF, 0xFF]);
        file.extend_from_slice(between);
        file.extend(segment(0xDA, &[1, 1, 0, 0, 0x3F, 0]));
        file.extend_from_slice(&[0x44, 0x55, 0xFF, 0xD9]);
        file.extend_from_slice(trailer);
        file
    }

    #[test]
    fn data_after_the_end_of_a_jpeg_is_removed() {
        let mut file = samples::jpeg(10, 10, "x");
        file.extend_from_slice(b"\xFF\xD8motion photo video");
        let photo = check_photo(&file).unwrap();
        assert!(!contains(&photo.bytes, "motion photo video"));
        assert!(
            photo
                .bytes
                .ends_with(&[0x12, 0x34, 0xFF, 0x00, 0x56, 0xFF, 0xD9])
        );
    }

    #[test]
    fn segments_between_scans_are_cleaned_too() {
        let mut between = segment(0xFE, b"comment 41.0N");
        between.extend(segment(0xE1, b"Exif\0\0GPS 41.0N"));
        between.extend(segment(0xC4, b"\x00huffman table"));
        let file = two_scan_jpeg(&between, b"trailer 41.0N");
        let photo = check_photo(&file).unwrap();
        assert_eq!((photo.width, photo.height), (10, 10));
        assert!(!contains(&photo.bytes, "41.0N"));
        // The table between the scans and both scans' data stay, stuffing and restarts included.
        assert!(contains(&photo.bytes, "huffman table"));
        let first_scan = [0x11, 0xFF, 0x00, 0xD9, 0x22, 0xFF, 0xD0, 0x33];
        assert!(
            photo
                .bytes
                .windows(first_scan.len())
                .any(|w| w == first_scan)
        );
        assert!(photo.bytes.ends_with(&[0x44, 0x55, 0xFF, 0xD9]));
        assert_eq!(check_photo(&photo.bytes).unwrap().bytes, photo.bytes);
    }

    /// The first frame header gives the size decoders allocate for; a second one must not replace
    /// it with a smaller size (SR-38).
    #[test]
    fn a_second_jpeg_frame_header_is_refused() {
        let frame = |marker, side: u16| {
            let [high, low] = side.to_be_bytes();
            segment(marker, &[8, high, low, high, low, 1, 1, 0x11, 0])
        };
        let scan = [segment(0xDA, &[1, 1, 0, 0, 0x3F, 0]), vec![0x11, 0x22]].concat();
        let file = |parts: &[&[u8]]| {
            let mut file = vec![0xFF, 0xD8];
            file.extend(parts.concat());
            file.extend_from_slice(&[0xFF, 0xD9]);
            file
        };
        let huge = frame(0xC2, 60_000);
        let small = frame(0xC0, 10);
        assert!(check_photo(&file(&[&small, &scan, &scan])).is_ok());
        // Between two scans, before the first scan, and after the last one.
        assert_eq!(refused(&file(&[&huge, &scan, &small, &scan])), UNREADABLE);
        assert_eq!(refused(&file(&[&huge, &small, &scan])), UNREADABLE);
        assert_eq!(refused(&file(&[&huge, &scan, &small])), UNREADABLE);
    }

    /// The size is read inside the frame header, never from the segment after it.
    #[test]
    fn a_short_jpeg_frame_header_is_refused() {
        for data in [&[][..], &[8], &[8, 0, 10], &[8, 0, 10, 0]] {
            let mut file = vec![0xFF, 0xD8];
            file.extend(segment(0xC0, data));
            file.extend(segment(0xDA, &[1, 1, 0, 0, 0x3F, 0]));
            file.extend_from_slice(&[0x11, 0x22, 0xFF, 0xD9]);
            assert_eq!(refused(&file), UNREADABLE, "{data:?}");
        }
    }

    #[test]
    fn segments_decoders_do_not_need_are_removed() {
        // Reserved markers, JPG (C8) and JPG0-JPG13 (F0-FD).
        let between: Vec<u8> = [0x02, 0xBF, 0xC8, 0xF0, 0xFD]
            .into_iter()
            .flat_map(|marker| segment(marker, b"hidden"))
            .chain(segment(0xDB, b"\x00quantization table"))
            .chain(segment(0xDD, &[0, 4]))
            .collect();
        let photo = check_photo(&two_scan_jpeg(&between, b"")).unwrap();
        assert!(!contains(&photo.bytes, "hidden"));
        assert!(contains(&photo.bytes, "quantization table"));
        assert!(
            photo
                .bytes
                .windows(6)
                .any(|w| w == [0xFF, 0xDD, 0, 4, 0, 4])
        );
    }

    #[test]
    fn only_an_icc_profile_app2_is_kept() {
        let mut file = samples::jpeg(10, 10, "x");
        let mut app2 = segment(0xE2, b"ICC_PROFILE\0\x01\x01colour data");
        app2.extend(segment(0xE2, b"MPF\0MM\0\x2Asecond image index"));
        file.splice(2..2, app2);
        let photo = check_photo(&file).unwrap();
        assert!(contains(&photo.bytes, "colour data"));
        assert!(!contains(&photo.bytes, "second image index"));
    }

    #[test]
    fn a_jpeg_scan_without_its_end_is_refused() {
        let file = samples::jpeg(10, 10, "x");
        assert_eq!(refused(&file[..file.len() - 2]), UNREADABLE);
    }

    /// An extended WebP: a VP8X canvas of `canvas` and `frame` as its image chunk.
    fn webp_with(canvas: (u32, u32), kind: &[u8; 4], frame: &[u8]) -> Vec<u8> {
        let mut vp8x = vec![0, 0, 0, 0];
        vp8x.extend_from_slice(&(canvas.0 - 1).to_le_bytes()[..3]);
        vp8x.extend_from_slice(&(canvas.1 - 1).to_le_bytes()[..3]);
        let mut body = b"WEBP".to_vec();
        for (kind, data) in [(b"VP8X", vp8x.as_slice()), (kind, frame)] {
            body.extend_from_slice(kind);
            body.extend_from_slice(&(data.len() as u32).to_le_bytes());
            body.extend_from_slice(data);
            if data.len() % 2 == 1 {
                body.push(0);
            }
        }
        let mut file = b"RIFF".to_vec();
        file.extend_from_slice(&(body.len() as u32).to_le_bytes());
        file.extend(body);
        file
    }

    fn vp8l(width: u32, height: u32) -> Vec<u8> {
        let mut data = vec![0x2F];
        data.extend_from_slice(&((width - 1) | (height - 1) << 14).to_le_bytes());
        data.extend_from_slice(&[0, 0, 0]);
        data
    }

    fn vp8(width: u16, height: u16) -> Vec<u8> {
        let mut data = vec![0, 0, 0, 0x9D, 0x01, 0x2A];
        data.extend_from_slice(&width.to_le_bytes());
        data.extend_from_slice(&height.to_le_bytes());
        data.extend_from_slice(&[0, 0]);
        data
    }

    #[test]
    fn a_webp_frame_must_match_its_canvas() {
        assert!(check_photo(&webp_with((10, 10), b"VP8L", &vp8l(10, 10))).is_ok());
        assert!(check_photo(&webp_with((10, 10), b"VP8 ", &vp8(10, 10))).is_ok());
        // A small canvas hiding a frame over the pixel limit, any other mismatch, no frame.
        assert_eq!(
            refused(&webp_with((10, 10), b"VP8L", &vp8l(PHOTO_MAX_SIDE * 2, 10))),
            UNREADABLE
        );
        assert_eq!(
            refused(&webp_with((10, 10), b"VP8 ", &vp8(10, 11))),
            UNREADABLE
        );
        assert_eq!(refused(&webp_with((10, 10), b"ALPH", &[0, 0])), UNREADABLE);
    }

    #[test]
    fn animated_images_are_refused_for_now() {
        let mut png = samples::png(10, 10, "x");
        let at = png.len() - 12;
        let mut actl = 8u32.to_be_bytes().to_vec();
        actl.extend_from_slice(b"acTL");
        actl.extend_from_slice(&[0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0]);
        png.splice(at..at, actl);
        assert_eq!(refused(&png), ANIMATED);

        let mut webp = samples::webp(10, 10, "x");
        webp[20] |= WEBP_ANIMATION;
        assert_eq!(refused(&webp), ANIMATED);
    }
}
