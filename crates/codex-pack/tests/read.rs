//! `read` takes a `.codexpack` (gzip tar) and refuses anything that is not
//! plain data, each with its own error (technical-requirements R-1, D-16).

mod common;

use codex_pack::{FORM, MAX_IMAGE_BYTES, MAX_PACK_BYTES, ReadError, SHA_LIST, read};
use flate2::{Compression, write::GzEncoder};
use lopdf::{Object, dictionary};
use sha2::{Digest, Sha256};
use tar::{Builder, EntryType, Header};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest-of-image";
const JPEG: &[u8] = b"\xff\xd8\xff\xe0rest-of-image";

enum M<'a> {
    File(&'a str, &'a [u8]),
    Link(&'a str, EntryType),
}

fn sums(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut names: Vec<_> = files.to_vec();
    names.sort();
    names
        .iter()
        .map(|(n, b)| format!("{:x}  {n}\n", Sha256::digest(b)))
        .collect::<String>()
        .into_bytes()
}

/// Builds the gzip tar with raw header names, so unsafe paths reach `read`.
fn build(members: &[M]) -> Vec<u8> {
    let mut tar = Builder::new(GzEncoder::new(Vec::new(), Compression::default()));
    for m in members {
        let mut h = Header::new_old();
        let (name, data): (&str, &[u8]) = match m {
            M::File(n, d) => (n, d),
            M::Link(n, t) => {
                h.set_entry_type(*t);
                h.set_link_name("MANIFEST.json").unwrap();
                (n, &[])
            }
        };
        h.as_old_mut().name[..name.len()].copy_from_slice(name.as_bytes());
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        tar.append(&h, data).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}

/// A pack holding `files` plus a correct SHA list.
fn pack(files: &[(&str, &[u8])]) -> Vec<u8> {
    let s = sums(files);
    let mut ms: Vec<M> = files.iter().map(|(n, b)| M::File(n, b)).collect();
    ms.push(M::File(SHA_LIST, &s));
    build(&ms)
}

fn good_files() -> Vec<(&'static str, &'static [u8])> {
    vec![
        ("MANIFEST.json", b"{\"pack_id\":\"example\"}"),
        ("ability.json", b"[]"),
        ("layout/sheet.json", b"{}"),
        ("images/logo.png", PNG),
        ("images/photo.jpeg", JPEG),
    ]
}

fn refused(bytes: &[u8]) -> Vec<ReadError> {
    read(bytes).expect_err("the pack must be refused")
}

#[test]
fn read_accepts_a_good_pack_and_returns_every_member() {
    let p = read(&pack(&good_files())).expect("a good pack reads");
    let names: Vec<_> = p.members.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "MANIFEST.json",
            "ability.json",
            "images/logo.png",
            "images/photo.jpeg",
            "layout/sheet.json"
        ]
    );
    assert_eq!(p.members["images/logo.png"], PNG);
}

#[test]
fn read_refuses_a_member_path_with_a_parent_step() {
    let mut f = good_files();
    f.push(("images/../../escape.json", b"[]"));
    assert_eq!(
        refused(&pack(&f)),
        [ReadError::UnsafePath {
            member: "images/../../escape.json".into()
        }]
    );
}

#[test]
fn read_refuses_a_member_path_with_a_leading_slash() {
    let mut f = good_files();
    f.push(("/etc/x.json", b"[]"));
    assert_eq!(
        refused(&pack(&f)),
        [ReadError::UnsafePath {
            member: "/etc/x.json".into()
        }]
    );
}

#[test]
fn read_refuses_a_symbolic_link_and_a_hard_link() {
    let f = good_files();
    let s = sums(&f);
    let mut ms: Vec<M> = f.iter().map(|(n, b)| M::File(n, b)).collect();
    ms.push(M::File(SHA_LIST, &s));
    ms.push(M::Link("soft.json", EntryType::Symlink));
    ms.push(M::Link("hard.json", EntryType::Link));
    assert_eq!(
        refused(&build(&ms)),
        [
            ReadError::Link {
                member: "soft.json".into()
            },
            ReadError::Link {
                member: "hard.json".into()
            }
        ]
    );
}

#[test]
fn read_refuses_a_script_member() {
    let mut f = good_files();
    f.push(("install.sh", b"#!/bin/sh\n"));
    assert_eq!(
        refused(&pack(&f)),
        [ReadError::NotData {
            member: "install.sh".into()
        }]
    );
}

#[test]
fn read_refuses_an_image_over_the_image_limit() {
    let mut big = PNG.to_vec();
    big.resize(MAX_IMAGE_BYTES as usize + 1, 0);
    let mut f = good_files();
    f.push(("images/big.png", &big));
    assert_eq!(
        refused(&pack(&f)),
        [ReadError::ImageTooLarge {
            member: "images/big.png".into(),
            bytes: MAX_IMAGE_BYTES + 1
        }]
    );
}

#[test]
fn read_refuses_a_png_whose_bytes_are_not_png() {
    let mut f = good_files();
    f.push(("images/fake.png", JPEG));
    f.push(("images/fake.jpg", b"#!/bin/sh\n"));
    assert_eq!(
        refused(&pack(&f)),
        [
            ReadError::ImageBytesNotItsType {
                member: "images/fake.jpg".into()
            },
            ReadError::ImageBytesNotItsType {
                member: "images/fake.png".into()
            },
        ]
    );
}

#[test]
fn read_refuses_a_member_whose_sha_does_not_match_the_list() {
    let f = good_files();
    let s = sums(&f);
    let mut ms: Vec<M> = f.iter().map(|(n, b)| M::File(n, b)).collect();
    ms[1] = M::File("ability.json", b"[1]");
    ms.push(M::File(SHA_LIST, &s));
    assert_eq!(
        refused(&build(&ms)),
        [ReadError::ShaMismatch {
            member: "ability.json".into()
        }]
    );
}

#[test]
fn read_refuses_a_member_missing_from_the_sha_list_and_a_listed_name_that_is_absent() {
    let f = good_files();
    let mut s = sums(&f[1..]);
    s.extend(format!("{:x}  gone.json\n", Sha256::digest(b"[]")).bytes());
    let mut ms: Vec<M> = f.iter().map(|(n, b)| M::File(n, b)).collect();
    ms.push(M::File(SHA_LIST, &s));
    assert_eq!(
        refused(&build(&ms)),
        [
            ReadError::ShaListedButAbsent {
                member: "gone.json".into()
            },
            ReadError::ShaNotListed {
                member: "MANIFEST.json".into()
            },
        ]
    );
}

#[test]
fn read_refuses_a_pack_without_a_sha_list_or_with_a_malformed_line() {
    let f = good_files();
    let ms: Vec<M> = f.iter().map(|(n, b)| M::File(n, b)).collect();
    assert_eq!(refused(&build(&ms)), [ReadError::ShaListMissing]);

    let mut ms: Vec<M> = f.iter().map(|(n, b)| M::File(n, b)).collect();
    let mut s = sums(&f);
    s.extend(b"not-a-hash  MANIFEST.json\n");
    ms.push(M::File(SHA_LIST, &s));
    assert_eq!(
        refused(&build(&ms)),
        [ReadError::ShaListMalformed { line: f.len() + 1 }]
    );
}

#[test]
fn read_refuses_a_member_name_given_twice() {
    let f = good_files();
    let s = sums(&f);
    let mut ms: Vec<M> = f.iter().map(|(n, b)| M::File(n, b)).collect();
    ms.push(M::File("ability.json", b"[]"));
    ms.push(M::File(SHA_LIST, &s));
    assert_eq!(
        refused(&build(&ms)),
        [ReadError::DuplicateMember {
            member: "ability.json".into()
        }]
    );
}

#[test]
fn read_refuses_a_file_over_the_pack_limit() {
    let bytes = vec![0u8; MAX_PACK_BYTES as usize + 1];
    assert_eq!(
        refused(&bytes),
        [ReadError::PackTooLarge {
            bytes: MAX_PACK_BYTES + 1
        }]
    );
}

#[test]
fn read_refuses_contents_that_unpack_past_the_pack_limit() {
    let zeros = vec![0u8; MAX_PACK_BYTES as usize + 1];
    let bytes = pack(&[("MANIFEST.json", &zeros)]);
    assert!(
        bytes.len() < 1024 * 1024,
        "the test needs a small file that unpacks large"
    );
    assert_eq!(refused(&bytes), [ReadError::UnpackedTooLarge]);
}

#[test]
fn read_refuses_bytes_that_are_not_a_gzip_tar() {
    assert!(matches!(
        refused(b"{\"plain\":\"json\"}").as_slice(),
        [ReadError::NotGzipTar(_)]
    ));
}

fn with_form(form: &[u8]) -> Vec<u8> {
    let mut f = good_files();
    f.push((FORM, form));
    pack(&f)
}

/// What the pack is refused for, the form being its only fault.
fn form_refused(form: Vec<u8>) -> Vec<ReadError> {
    refused(&with_form(&form))
}

#[test]
fn read_accepts_one_clean_sheet_form_at_its_fixed_path() {
    let form = common::clean_form();
    let p = read(&with_form(&form)).expect("a pack with a clean sheet form reads");
    assert_eq!(p.members[FORM], form);
    // Packed into compressed object streams, the same form still reads.
    let packed = common::Form::new(&["Box 1"]).bytes_in_object_streams();
    read(&with_form(&packed)).expect("a clean form in object streams reads");
}

#[test]
fn read_refuses_a_form_holding_a_script_form_script() {
    // A link whose action runs a script.
    let mut form = common::Form::new(&["Box 1"]);
    form.annotate(dictionary! {
        "Type" => "Annot", "Subtype" => "Link", "Rect" => vec![0.into(), 0.into(), 9.into(), 9.into()],
        "A" => dictionary! { "S" => "JavaScript", "JS" => Object::string_literal("app.alert(1)") },
    });
    let got = form_refused(form.bytes());
    assert!(
        matches!(got.as_slice(), [ReadError::FormScript { found }] if found.contains("JS") || found.contains("JavaScript")),
        "{got:?}"
    );
    // The same script hidden in a compressed object stream.
    let mut form = common::Form::new(&["Box 1"]);
    form.annotate(dictionary! {
        "Type" => "Annot", "Subtype" => "Link", "Rect" => vec![0.into(), 0.into(), 9.into(), 9.into()],
        "A" => dictionary! { "S" => "JavaScript", "JS" => Object::string_literal("app.alert(1)") },
    });
    let packed = form.bytes_in_object_streams();
    assert!(
        !packed.windows(10).any(|w| w == b"JavaScript"),
        "the script is compressed, not plain"
    );
    let got = form_refused(packed);
    assert!(
        matches!(got.as_slice(), [ReadError::FormScript { .. }]),
        "{got:?}"
    );
    // An XFA form carries its scripts in XML.
    let mut form = common::Form::new(&["Box 1"]);
    let at = form.acro_form;
    form.set(at, "XFA", Object::string_literal("<xdp/>"));
    let got = form_refused(form.bytes());
    assert!(
        matches!(got.as_slice(), [ReadError::FormScript { found }] if found.contains("XFA")),
        "{got:?}"
    );
}

#[test]
fn read_refuses_a_form_holding_a_link_that_leaves_the_file_form_link() {
    for (action, key) in [("URI", "URI"), ("SubmitForm", "F"), ("GoToR", "F")] {
        let mut form = common::Form::new(&["Box 1"]);
        form.annotate(dictionary! {
            "Type" => "Annot", "Subtype" => "Link", "Rect" => vec![0.into(), 0.into(), 9.into(), 9.into()],
            "A" => dictionary! { "S" => action, key => Object::string_literal("https://example.invalid/x") },
        });
        let got = form_refused(form.bytes());
        assert!(
            matches!(got.as_slice(), [ReadError::FormLink { found }] if found.contains(action)),
            "{action}: {got:?}"
        );
    }
    // A link to a page of the form itself stays in the file and passes.
    let mut form = common::Form::new(&["Box 1"]);
    form.annotate(dictionary! {
        "Type" => "Annot", "Subtype" => "Link", "Rect" => vec![0.into(), 0.into(), 9.into(), 9.into()],
        "A" => dictionary! { "S" => "Named", "N" => "FirstPage" },
    });
    read(&with_form(&form.bytes())).expect("a link inside the form reads");
}

#[test]
fn read_refuses_a_form_holding_an_embedded_file_form_embedded_file() {
    let mut form = common::Form::new(&["Box 1"]);
    let file = form.doc.add_object(lopdf::Stream::new(
        dictionary! { "Type" => "EmbeddedFile" },
        b"MZ".to_vec(),
    ));
    let spec = form.doc.add_object(dictionary! {
        "Type" => "Filespec", "F" => Object::string_literal("a.exe"), "EF" => dictionary! { "F" => file },
    });
    let at = form.catalog;
    form.set(
        at,
        "Names",
        dictionary! { "EmbeddedFiles" => dictionary! { "Names" => vec![Object::string_literal("a.exe"), spec.into()] } },
    );
    let got = form_refused(form.bytes());
    assert!(
        matches!(got.as_slice(), [ReadError::FormEmbeddedFile { .. }]),
        "{got:?}"
    );
}

#[test]
fn read_refuses_a_form_holding_a_launch_or_open_action_form_launch() {
    let mut form = common::Form::new(&["Box 1"]);
    form.annotate(dictionary! {
        "Type" => "Annot", "Subtype" => "Link", "Rect" => vec![0.into(), 0.into(), 9.into(), 9.into()],
        "A" => dictionary! { "S" => "Launch", "Win" => dictionary! { "F" => Object::string_literal("cmd") } },
    });
    let got = form_refused(form.bytes());
    assert!(
        matches!(got.as_slice(), [ReadError::FormLaunch { found }] if found.contains("Launch")),
        "{got:?}"
    );
    // An action the file runs by itself when it opens.
    let mut form = common::Form::new(&["Box 1"]);
    let at = form.catalog;
    form.set(
        at,
        "OpenAction",
        dictionary! { "S" => "Named", "N" => "Print" },
    );
    let got = form_refused(form.bytes());
    assert!(
        matches!(got.as_slice(), [ReadError::FormLaunch { found }] if found.contains("OpenAction")),
        "{got:?}"
    );
}

#[test]
fn read_refuses_a_form_that_is_not_a_pdf_or_cannot_be_read_form_not_pdf() {
    // Not a PDF by its bytes.
    let got = form_refused(b"<html>not a form</html>".to_vec());
    assert!(
        matches!(got.as_slice(), [ReadError::FormNotPdf { .. }]),
        "{got:?}"
    );
    // It opens like a PDF but holds nothing a reader can open.
    let got = form_refused(b"%PDF-1.7\n%%EOF\n".to_vec());
    assert!(
        matches!(got.as_slice(), [ReadError::FormNotPdf { .. }]),
        "{got:?}"
    );
    // A good form cut short.
    let whole = common::clean_form();
    let got = form_refused(whole[..whole.len() / 2].to_vec());
    assert!(
        matches!(got.as_slice(), [ReadError::FormNotPdf { .. }]),
        "{got:?}"
    );
}

#[test]
fn read_refuses_a_second_form_or_a_form_at_another_path_extra_form() {
    let form = common::clean_form();
    let mut f = good_files();
    f.push((FORM, &form));
    f.push(("form/second.pdf", &form));
    f.push(("sheet.pdf", &form));
    assert_eq!(
        refused(&pack(&f)),
        [
            ReadError::ExtraForm {
                member: "form/second.pdf".into()
            },
            ReadError::ExtraForm {
                member: "sheet.pdf".into()
            }
        ]
    );
}
