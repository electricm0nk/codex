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

/// A two-page form of widgets and check boxes (invented names): the clean form's four text
/// fields; `Notes`, one text field with three widgets (pages 1, 2, 2); `Pair`, one check box
/// field with two widgets (on states `Left` and `Right`); `Tick 1` to `Tick 4`, check boxes of
/// one widget each (on state `Yes`); and `Blank`, a check box whose appearance has no on state.
pub fn widget_form() -> Vec<u8> {
    let mut doc = Document::with_version("1.7");
    let pages = doc.new_object_id();
    let page_ids: Vec<ObjectId> = (0..2)
        .map(|_| {
            doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => pages,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            })
        })
        .collect();
    doc.objects.insert(
        pages,
        Object::Dictionary(dictionary! {
            "Type" => "Pages", "Kids" => page_ids.iter().map(|&p| p.into()).collect::<Vec<Object>>(), "Count" => 2,
        }),
    );
    let mut annots: [Vec<Object>; 2] = [Vec::new(), Vec::new()];
    let mut top: Vec<Object> = Vec::new();
    let rect = || vec![10.into(), 10.into(), 30.into(), 30.into()];
    // A check box widget's normal appearance: one stream per state name.
    let states = |doc: &mut Document, names: &[&str]| {
        let mut n = Dictionary::new();
        for name in names {
            let s = doc.add_object(lopdf::Stream::new(dictionary! {}, Vec::new()));
            n.set(name.as_bytes().to_vec(), s);
        }
        dictionary! { "N" => n }
    };
    // A field that is its own widget, on page 1.
    let lone = |doc: &mut Document,
                annots: &mut [Vec<Object>; 2],
                name: &str,
                ft: &str,
                on: Option<&str>| {
        let mut d = dictionary! {
            "Type" => "Annot", "Subtype" => "Widget", "FT" => ft,
            "T" => Object::string_literal(name), "Rect" => rect(), "P" => page_ids[0],
        };
        if let Some(on) = on {
            let names: Vec<&str> = if on.is_empty() {
                vec!["Off"]
            } else {
                vec![on, "Off"]
            };
            d.set("AP", states(doc, &names));
        }
        let id = doc.add_object(d);
        annots[0].push(id.into());
        id
    };
    for name in ["Box 1", "Box 2", "Box 3"] {
        top.push(lone(&mut doc, &mut annots, name, "Tx", None).into());
    }
    for name in ["Tick 1", "Tick 2", "Tick 3", "Tick 4"] {
        top.push(lone(&mut doc, &mut annots, name, "Btn", Some("Yes")).into());
    }
    top.push(lone(&mut doc, &mut annots, "Blank", "Btn", Some("")).into());
    // `Sheet.Name`: a parent field with one named child.
    let sheet = doc.new_object_id();
    let name_kid = doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx", "T" => Object::string_literal("Name"),
        "Rect" => rect(), "P" => page_ids[0], "Parent" => sheet,
    });
    annots[0].push(name_kid.into());
    doc.objects.insert(
        sheet,
        Object::Dictionary(
            dictionary! { "T" => Object::string_literal("Sheet"), "Kids" => vec![name_kid.into()] },
        ),
    );
    top.push(sheet.into());
    // Fields whose widgets are kids with no name of their own, in /Kids order.
    let multi = |doc: &mut Document,
                 annots: &mut [Vec<Object>; 2],
                 name: &str,
                 ft: &str,
                 on: &[Option<&str>],
                 on_page: &[usize]| {
        let field = doc.new_object_id();
        let mut kids = Vec::new();
        for (state, &p) in on.iter().zip(on_page) {
            let mut w = dictionary! {
                "Type" => "Annot", "Subtype" => "Widget", "Rect" => rect(), "P" => page_ids[p], "Parent" => field,
            };
            if let Some(state) = state {
                w.set("AP", states(doc, &[state, "Off"]));
            }
            let id = doc.add_object(w);
            annots[p].push(id.into());
            kids.push(id.into());
        }
        doc.objects.insert(
            field,
            Object::Dictionary(
                dictionary! { "FT" => ft, "T" => Object::string_literal(name), "Kids" => kids },
            ),
        );
        field
    };
    top.push(
        multi(
            &mut doc,
            &mut annots,
            "Notes",
            "Tx",
            &[None, None, None],
            &[0, 1, 1],
        )
        .into(),
    );
    top.push(
        multi(
            &mut doc,
            &mut annots,
            "Pair",
            "Btn",
            &[Some("Left"), Some("Right")],
            &[0, 0],
        )
        .into(),
    );
    for (p, list) in page_ids.iter().zip(annots) {
        page_dict(&mut doc, *p).set("Annots", list);
    }
    let acro_form = doc.add_object(dictionary! { "Fields" => top });
    let catalog = doc
        .add_object(dictionary! { "Type" => "Catalog", "Pages" => pages, "AcroForm" => acro_form });
    doc.trailer.set("Root", catalog);
    let mut out = Vec::new();
    doc.save_to(&mut out).expect("the form saves");
    out
}
