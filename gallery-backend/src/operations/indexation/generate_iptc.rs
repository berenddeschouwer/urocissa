use crate::public::structure::abstract_data::AbstractData;
use anyhow::{Context, Result, anyhow};
use regex::Regex;
use std::{collections::BTreeMap, fs::File, path::Path, sync::LazyLock, io::{Read, Seek, SeekFrom}};
use image::{ImageDecoder, ImageReader};
use gamut_metadata::{ConflictPolicy, Metadata, MetadataBlock, MetadataExtractor};
use gamut_iptc::{IptcReader, PhotoMetadata, iim};
use gamut_xmp::{WellKnownNs, XmpArray, XmpItem, XmpMeta, XmpProperty, XmpValue};
use matroska::{Matroska, TagValue};
use mp4box::parser::read_box_header;

const XMP_UUID: [u8; 16] = [
    0xbe, 0x7a, 0xcf, 0xcb, 0x97, 0xa9, 0x42, 0xe8,
    0x9c, 0x71, 0x99, 0x94, 0x91, 0xe3, 0xaf, 0xac,
];

/// UNRESOLVED
///
///  metadata.rs wants serializable data
///  Changing PhotoMetadata back to BTreeMap would fix that
///  What exactly do prop.namespace and prop.name look like, printed?
///  do we need format!("{}:{}", prop.namespace, prop.name);
///
/// From meta.xmp() (which holds both XMP and reconciled IPTC properties)

fn short_prefix(ns_uri: &str) -> &str {
    match ns_uri {
        u if u == WellKnownNs::DublinCore.uri() => "dc",
        u if u == WellKnownNs::Photoshop.uri() => "photoshop",
        u if u == WellKnownNs::Iptc4XmpCore.uri() => "Iptc4xmpCore",
        u if u == WellKnownNs::Iptc4XmpExt.uri() => "Iptc4xmpExt",
        u if u == WellKnownNs::Xmp.uri() => "xmp",
        u if u == WellKnownNs::XmpRights.uri() => "xmpRights",
        u if u == WellKnownNs::Exif.uri() => "exif",
        u if u == WellKnownNs::Tiff.uri() => "tiff",
        other => other,
    }
}

fn format_xmp_array(array: &XmpArray) -> String {
    match array {
        XmpArray::Alt(v) | XmpArray::Bag(v) | XmpArray::Seq(v) => {
            v.iter()
                .map(|x| match x {
                    XmpItem { value: val, qualifiers } => {
                        format_xmp_value(val)
                    },
                    _ => "".to_string(),
                })
                .filter(|x| !x.is_empty())
                .collect::<Vec<String>>()
                .join(",")
        },
        e => "".to_string(),
    }
}

fn format_xmp_value(val: &XmpValue) -> String {
    match val {
        XmpValue::Array(a) => {
            format_xmp_array(a)
        },
        XmpValue::Simple(s) => {
            s.to_string()
        },
        _ => "".to_string(),
    }
}

// used for debugging
pub fn format_property(prop: &XmpProperty) -> String {
    let key = format!("{}:{}", short_prefix(&prop.namespace), prop.name);
    let value = format_xmp_value(&prop.value);
    let a = format!("{key}: {value}");
    warn!("a={}", a);
    a
}

/// Extract iptc metadata for images. On any failure, returns the original
/// map (possibly empty). Errors inside `read_iptc` carry detailed context.
pub fn generate_iptc_for_image(abstract_data: &AbstractData) -> BTreeMap<String, String> {
    warn!("generate_iptc_for_image_path()");
    generate_iptc_for_image_path(&abstract_data.imported_path())
}

pub fn generate_iptc_for_image_path(file_path: &Path) -> BTreeMap<String, String> {
    warn!("generate_iptc_for_image_path()");
    let iptc = match read_iptc(file_path) {
        Err(e) => {
            warn!("Found error: {:#?}", e);
            Metadata::default()
        },
        Ok(i)  => {
            warn!("Got metadata: {:#?}", i);
            i
        },
    };
        //.unwrap_or_default()
    iptc.xmp
        .unwrap_or_default()
        .properties
        .iter()
        .map(|prop|
        {
            format_property(prop);
            (format!("{}:{}", short_prefix(&prop.namespace), prop.name),
             format_xmp_value(&prop.value))
        })
        .filter(|(_, x)| !x.is_empty())
        .collect()
}

/// Open the file, read iptc data and attach *context* to every fallible step.
fn read_iptc(file_path: &Path) -> Result<Metadata> {
    // Gamut doesn't have a .guessed_format(), which is why image::ImageReader is used
    // to find the xmp blob.
    warn!("read_iptc({})", file_path.display());
    let reader = ImageReader::open(file_path)
        .context(format!("failed to open file {}", file_path.display()))?
        .with_guessed_format()
        .context(format!("failed to guess file format of {}", file_path.display()))?;
    let mut decoder = reader.into_decoder()
        .context(format!("failed to create decoder"))?;

    // not found should be None.  If there is context, the data is corrupt.
    let embedded_xmp_bytes = decoder.xmp_metadata()
        .context(format!("failed to read xmp metadata"))?;
    // If there is a sidecar (eg. once-off sync), read it.
    let sidecar_xmp_bytes = std::fs::read(file_path.with_extension("xmp")).ok();
    let xmp_bytes = sidecar_xmp_bytes.or(embedded_xmp_bytes);

    // legacy IPTC
    let iptc_bytes = decoder.iptc_metadata()
        .context(format!("failed to read iptc metadata"))?;

    let mut blocks = Vec::new();
    if let Some(xmp) = xmp_bytes.as_deref() {
        warn!("we have some xmp data: size={}", xmp.len());
        blocks.push(MetadataBlock::Xmp(xmp));
    }
    if let Some(iptc_iim) = iptc_bytes.as_deref() {
        warn!("we have some iim data: size={}", iptc_iim.len());
        warn!("we have some iim data: vec={:#?}", iptc_iim);
        // Image.Decoder sometimes returns extra data if IIM exists and is empty
        // If that's true, look for IIM, 0x04 0x04 (start header), 0 (no records), 0 (4 bytes, length)
        /*
        ++     56,
++     66,
++     73,
++     77,
++     4,
++     4,
++     0,
++     0,
++     0,
++     0,
++     0,
*/
        if let Ok(parsed) = iim::IimBlock::parse(iptc_iim) {
            blocks.push(MetadataBlock::IptcIim(iptc_iim));
        }
    }

    warn!("merging");
    let meta = MetadataExtractor::new()
        .policy(ConflictPolicy::XmpWins)
        .extract(&blocks)
        .context(format!("Failed to parse iptc metadata"))?;

    warn!("meta={:#?}", meta);
    Ok(meta)
}

static RE_VIDEO_INFO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(.*?)=(.*?)\n").expect("regex compilation failure"));

/// Extract iptc metadata for images. On any failure, returns the original
/// map (possibly empty).
pub fn generate_iptc_for_video(abstract_data: &AbstractData) -> BTreeMap<String, String> {
    generate_iptc_for_video_path(&abstract_data.imported_path())
}

pub fn generate_iptc_for_video_path(file_path: &Path) -> BTreeMap<String, String> {
    read_video_iptc(file_path, ConflictPolicy::XmpWins)
        .unwrap_or_default()
        .xmp
        .properties
        .iter()
        .map(|prop|
            (format!("{}:{}", short_prefix(&prop.namespace), prop.name),
             format_xmp_value(&prop.value)))
        .collect()
}

/// Unified entry point for MP4, MOV, MKV, and WebM
pub fn read_video_iptc(
    file_path: &Path,
    policy: ConflictPolicy,
) -> Result<PhotoMetadata> {
    // 1. Check for sibling .xmp sidecar first (optional)
    let sidecar_xmp = std::fs::read(file_path.with_extension("xmp")).ok();

    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    // 2. Extract embedded XMP and native container tags per format
    let (embedded_xmp, native_tag_xmp) = match ext.as_str() {
        "mp4" | "mov" | "m4v" => (extract_isobmff_xmp(file_path)
            .context(format!("Failed to extract isobmff data for {}", file_path.display()))?,
            None),
        "mkv" | "webm" => extract_matroska_sources(file_path)
            .context(format!("Failed to extract matroska metdata for {}", file_path.display()))?,
        _ => return Err(anyhow!("Unsupported video container")),
    };

    // 3. Parse embedded/sidecar XMP if present
    let primary_xmp_bytes = sidecar_xmp.or(embedded_xmp);
    let primary_graph = match primary_xmp_bytes {
        Some(bytes) => Some(XmpMeta::from_packet(&bytes)?),
        None => None,
    };

    // 4. Reconcile primary XMP with native container tags using ConflictPolicy
    let reconciled_graph = reconcile_xmp_graphs(primary_graph, native_tag_xmp, policy);

    // 5. Feed into IptcReader to produce gamut_iptc::PhotoMetadata
    //let final_packet = reconciled_graph.to_packet();
    let reader = IptcReader::new().policy(policy);
    // now we have meta: PhotoMetadata
    let meta = reader.read(None, Some(&reconciled_graph))?;

    Ok(meta)
}

/// Overlays two XmpMeta graphs according to ConflictPolicy
fn reconcile_xmp_graphs(
    xmp: Option<XmpMeta>,
    container_tags: Option<XmpMeta>,
    policy: ConflictPolicy,
) -> XmpMeta {
    let (base, override_graph) = match policy {
        ConflictPolicy::XmpWins => (container_tags, xmp),
        ConflictPolicy::IimWins => (xmp, container_tags),
        _ => (container_tags, xmp),
    };

    let mut merged = base.unwrap_or_else(XmpMeta::new);
    if let Some(winner) = override_graph {
        for prop in winner.properties {
            // Remove existing property with same namespace + name before inserting winner
            merged
                .properties
                .retain(|p| !(p.namespace == prop.namespace && p.name == prop.name));
            merged.properties.push(prop);
        }
    }
    merged
}

/// Extracts XMP and maps native SimpleTags from MKV / WebM
fn extract_matroska_sources(
    file_path: &Path,
) -> Result<(Option<Vec<u8>>, Option<XmpMeta>)> {
    let file = File::open(file_path)?;
    let mkv = Matroska::open(file)?;

    // Check Attachments for embedded XMP
    let mut embedded_xmp = mkv
        .attachments
        .iter()
        .find(|a| a.mime_type == "application/rdf+xml" || a.name.to_ascii_lowercase().ends_with(".xmp"))
        .map(|a| a.data.clone());

    let dc = WellKnownNs::DublinCore.uri();
    let ps = WellKnownNs::Photoshop.uri();
    let mut tag_xmp = XmpMeta::new();
    let mut has_mapped_tags = false;

    for tag in &mkv.tags {
        for simple in &tag.simple {
            let Some(TagValue::String(val)) = &simple.value else {
                continue;
            };

            match simple.name.to_ascii_uppercase().as_str() {
                "XMP" | "_XMP" if embedded_xmp.is_none() => {
                    embedded_xmp = Some(val.as_bytes().to_vec());
                }
                "TITLE" => {
                    tag_xmp.set_lang_alt(dc, "title", "x-default", val);
                    has_mapped_tags = true;
                }
                "DESCRIPTION" | "SYNOPSIS" => {
                    tag_xmp.set_lang_alt(dc, "description", "x-default", val);
                    has_mapped_tags = true;
                }
                "COPYRIGHT" => {
                    tag_xmp.set_lang_alt(dc, "rights", "x-default", val);
                    has_mapped_tags = true;
                }
                "ARTIST" | "DIRECTOR" => {
                    let creators = vec![
                        XmpItem {
                            value: XmpValue::Simple(val.to_string()),
                            qualifiers: Vec::new(),
                        }
                    ];
                    let prop = XmpProperty {
                        namespace: dc.to_string(),
                        name: "creator".to_string(),
                        value: XmpValue::Array(XmpArray::Seq(creators)),
                        qualifiers: Vec::new(),
                    };
                    tag_xmp.set(prop);
                    has_mapped_tags = true;
                }
                "KEYWORDS" => {
                    let kw: Vec<XmpItem> = val
                                            .split(',')
                                            .map(str::trim)
                                            .filter(|s| !s.is_empty())
                                            .map(|s| XmpValue::Simple(s.to_string()))
                                            .map(|v| XmpItem { value: v, qualifiers: Vec::new() })
                                            .collect();
                    if !kw.is_empty() {
                        let prop = XmpProperty {
                            namespace: dc.to_string(),
                            name: "subject".to_string(),
                            value: XmpValue::Array(XmpArray::Bag(kw)),
                            qualifiers: Vec::new(),
                        };
                        tag_xmp.set(prop);
                        has_mapped_tags = true;
                    }
                }
                "DATE_RECORDED" => {
                    tag_xmp.set_text(ps, "DateCreated", val);
                    has_mapped_tags = true;
                }
                _ => {}
            }
        }
    }

    Ok((embedded_xmp, if has_mapped_tags { Some(tag_xmp) } else { None }))
}

/// Extracts XMP from MP4 ('uuid' box) or MOV ('moov/udta/XMP_')
fn extract_isobmff_xmp(file_path: &Path) -> Result<Option<Vec<u8>>> {
    let mut file = File::open(file_path)?;
    let file_len = file.metadata()?.len();

    while file.stream_position()? < file_len {
        let header = read_box_header(&mut file)?;
        let box_end = if header.size == 0 { file_len } else { header.start + header.size };

        match &header.typ.0 {
            b"uuid" => {
                let mut uuid = [0u8; 16];
                file.read_exact(&mut uuid)?;
                if uuid == XMP_UUID {
                    let len = (box_end - file.stream_position()?) as usize;
                    let mut xmp = vec![0u8; len];
                    file.read_exact(&mut xmp)?;
                    return Ok(Some(xmp));
                }
            }
            b"moov" | b"udta" => continue,
            b"XMP_" => {
                let len = (box_end - file.stream_position()?) as usize;
                let mut xmp = vec![0u8; len];
                file.read_exact(&mut xmp)?;
                return Ok(Some(xmp));
            }
            _ => {}
        }
        file.seek(SeekFrom::Start(box_end))?;
    }
    Ok(None)
}


#[cfg(test)]
mod tests {
    use super::collect_primary_iptc;

    struct TiffEntry {
        tag: u16,
        field_type: u16,
        count: u32,
        payload: Vec<u8>,
    }

    impl TiffEntry {
        fn ascii(tag: u16, value: &[u8], length: usize) -> Self {
            let mut payload = vec![0; length];
            payload[..value.len()].copy_from_slice(value);
            Self {
                tag,
                field_type: 2,
                count: u32::try_from(length).expect("test TIFF ASCII length fits u32"),
                payload,
            }
        }

        fn undefined(tag: u16, payload: Vec<u8>) -> Self {
            Self {
                tag,
                field_type: 7,
                count: u32::try_from(payload.len()).expect("test TIFF payload length fits u32"),
                payload,
            }
        }

        fn signed_rational(tag: u16, numerator: i32, denominator: i32) -> Self {
            let mut payload = Vec::with_capacity(8);
            payload.extend_from_slice(&numerator.to_le_bytes());
            payload.extend_from_slice(&denominator.to_le_bytes());
            Self {
                tag,
                field_type: 10,
                count: 1,
                payload,
            }
        }

        fn long(tag: u16, value: u32) -> Self {
            Self {
                tag,
                field_type: 4,
                count: 1,
                payload: value.to_le_bytes().to_vec(),
            }
        }
    }

    fn encoded_ifd_len(entries: &[TiffEntry]) -> usize {
        2 + entries.len() * 12
            + 4
            + entries
                .iter()
                .filter(|entry| entry.payload.len() > 4)
                .map(|entry| entry.payload.len())
                .sum::<usize>()
    }

    fn append_ifd(tiff: &mut Vec<u8>, entries: &[TiffEntry]) {
        let table_offset = tiff.len();
        let data_offset = table_offset + 2 + entries.len() * 12 + 4;
        tiff.resize(data_offset, 0);
        tiff[table_offset..table_offset + 2].copy_from_slice(
            &u16::try_from(entries.len())
                .expect("test TIFF entry count fits u16")
                .to_le_bytes(),
        );

        let mut next_payload_offset = data_offset;
        for (index, entry) in entries.iter().enumerate() {
            let entry_offset = table_offset + 2 + index * 12;
            tiff[entry_offset..entry_offset + 2].copy_from_slice(&entry.tag.to_le_bytes());
            tiff[entry_offset + 2..entry_offset + 4]
                .copy_from_slice(&entry.field_type.to_le_bytes());
            tiff[entry_offset + 4..entry_offset + 8].copy_from_slice(&entry.count.to_le_bytes());

            if entry.payload.len() <= 4 {
                tiff[entry_offset + 8..entry_offset + 8 + entry.payload.len()]
                    .copy_from_slice(&entry.payload);
            } else {
                tiff[entry_offset + 8..entry_offset + 12].copy_from_slice(
                    &u32::try_from(next_payload_offset)
                        .expect("test TIFF payload offset fits u32")
                        .to_le_bytes(),
                );
                tiff.extend_from_slice(&entry.payload);
                next_payload_offset += entry.payload.len();
            }
        }
    }

    fn padded_iptc_fixture() -> Vec<u8> {
        let mut ifd0 = vec![
            TiffEntry::ascii(0x010d, b"   ", 4),
            TiffEntry::ascii(0x010e, b"", 32),
            TiffEntry::ascii(0x010f, b"OPPO", 32),
            TiffEntry::ascii(0x0110, b"OPPO Reno6 Z 5G", 32),
            TiffEntry::ascii(0x0131, b"MediaTek Camera Application", 32),
            TiffEntry::ascii(0x0132, b"2023:03:29 18:42:05", 20),
            TiffEntry::ascii(0x013b, b"A\0B", 4),
            TiffEntry::ascii(0x8298, &[0xff], 2),
            TiffEntry::long(0x8769, 0),
        ];
        let iptc_ifd_offset = 8 + encoded_ifd_len(&ifd0);
        ifd0.last_mut().expect("IFD0 should not be empty").payload = u32::try_from(iptc_ifd_offset)
            .expect("test TIFF iptc offset fits u32")
            .to_le_bytes()
            .to_vec();

        let iptc_ifd = vec![
            TiffEntry::ascii(0x9003, b"2023:03:29 18:42:05", 20),
            TiffEntry::ascii(0x9011, b"+08:00", 32),
            TiffEntry::signed_rational(0x9204, 0, 1),
            TiffEntry::undefined(
                0x927c,
                vec![0x7b, 0x22, 0x78, 0x22, 0x3a, 0x31, 0x7d, 0, 0, 0],
            ),
            TiffEntry::undefined(0x9286, vec![0; 16]),
        ];

        let mut tiff = Vec::new();
        tiff.extend_from_slice(b"II");
        tiff.extend_from_slice(&42_u16.to_le_bytes());
        tiff.extend_from_slice(&8_u32.to_le_bytes());
        append_ifd(&mut tiff, &ifd0);
        assert_eq!(tiff.len(), iptc_ifd_offset);
        append_ifd(&mut tiff, &iptc_ifd);
        tiff
    }

    #[test]
    fn normalizes_padded_ascii_and_drops_empty_binary_metadata() {
        let iptc = iptc::Reader::new()
            .read_raw(padded_iptc_fixture())
            .expect("fixture should contain valid iptc data");
        let metadata = collect_primary_iptc(&iptc);

        assert_eq!(metadata.get("Make").map(String::as_str), Some("OPPO"));
        assert_eq!(
            metadata.get("Model").map(String::as_str),
            Some("OPPO Reno6 Z 5G")
        );
        assert_eq!(
            metadata.get("Software").map(String::as_str),
            Some("MediaTek Camera Application")
        );
        assert_eq!(
            metadata.get("OffsetTimeOriginal").map(String::as_str),
            Some("+08:00")
        );
        assert_eq!(
            metadata.get("DateTimeOriginal").map(String::as_str),
            Some("2023-03-29 18:42:05")
        );
        assert_eq!(
            metadata.get("ExposureBiasValue").map(String::as_str),
            Some("0 EV")
        );
        assert_eq!(
            metadata.get("Artist").map(String::as_str),
            Some("\"A\", \"B\"")
        );
        assert_eq!(
            metadata.get("Copyright").map(String::as_str),
            Some("\"\\xff\"")
        );
        assert!(!metadata.contains_key("DocumentName"));
        assert!(!metadata.contains_key("ImageDescription"));
        assert!(!metadata.contains_key("UserComment"));
        assert!(
            metadata
                .get("MakerNote")
                .is_some_and(|value| value.starts_with("0x7b2278223a317d"))
        );
    }
}
