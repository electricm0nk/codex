//! A small sheet form the tests build at run time: one page, invented field names, no
//! file of any publisher. A name `a.b` is field `b` under the parent field `a`.
// Each test file uses a part of this module.
#![allow(dead_code)]

use lopdf::{Dictionary, Document, Object, ObjectId, dictionary};

pub struct Form {
    pub doc: Document,
    pub catalog: ObjectId,
    pub acro_form: ObjectId,
    page: ObjectId,
}

impl Form {
    pub fn new(names: &[&str]) -> Self {
        let mut doc = Document::with_version("1.7");
        let pages = doc.new_object_id();
        let page = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Annots" => Vec::<Object>::new(),
        });
        doc.objects.insert(
            pages,
            Object::Dictionary(dictionary! {
                "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1,
            }),
        );
        let mut top = Vec::new();
        let mut widgets = Vec::new();
        for name in names {
            let widget = |t: &str| {
                dictionary! {
                    "Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx",
                    "T" => Object::string_literal(t),
                    "Rect" => vec![10.into(), 10.into(), 100.into(), 30.into()],
                    "P" => page,
                }
            };
            match name.split_once('.') {
                None => {
                    let id = doc.add_object(widget(name));
                    top.push(id.into());
                    widgets.push(id.into());
                }
                Some((parent, child)) => {
                    let parent_id = doc.new_object_id();
                    let mut kid = widget(child);
                    kid.set("Parent", parent_id);
                    let kid_id = doc.add_object(kid);
                    doc.objects.insert(
                        parent_id,
                        Object::Dictionary(dictionary! {
                            "T" => Object::string_literal(parent), "Kids" => vec![kid_id.into()],
                        }),
                    );
                    top.push(parent_id.into());
                    widgets.push(kid_id.into());
                }
            }
        }
        page_dict(&mut doc, page).set("Annots", widgets);
        let acro_form = doc.add_object(dictionary! { "Fields" => top });
        let catalog = doc.add_object(dictionary! {
            "Type" => "Catalog", "Pages" => pages, "AcroForm" => acro_form,
        });
        doc.trailer.set("Root", catalog);
        Form {
            doc,
            catalog,
            acro_form,
            page,
        }
    }

    /// Puts an annotation on the page.
    pub fn annotate(&mut self, annotation: Dictionary) {
        let id = self.doc.add_object(annotation);
        let page = page_dict(&mut self.doc, self.page);
        page.get_mut(b"Annots")
            .and_then(Object::as_array_mut)
            .expect("the page's annotations")
            .push(id.into());
    }

    /// Sets a key of a dictionary of the form.
    pub fn set(&mut self, at: ObjectId, key: &str, value: impl Into<Object>) {
        page_dict(&mut self.doc, at).set(key, value);
    }

    /// The file, every object written plainly.
    pub fn bytes(mut self) -> Vec<u8> {
        let mut out = Vec::new();
        self.doc.save_to(&mut out).expect("the form saves");
        out
    }

    /// The file with its objects packed into compressed object streams.
    pub fn bytes_in_object_streams(mut self) -> Vec<u8> {
        let mut out = Vec::new();
        self.doc.save_modern(&mut out).expect("the form saves");
        out
    }
}

fn page_dict(doc: &mut Document, id: ObjectId) -> &mut Dictionary {
    doc.get_object_mut(id)
        .and_then(Object::as_dict_mut)
        .expect("a dictionary of the form")
}

/// The clean form the good packs carry: three fields the map names and one it does not.
pub fn clean_form() -> Vec<u8> {
    Form::new(&["Box 1", "Box 2", "Box 3", "Sheet.Name"]).bytes()
}
