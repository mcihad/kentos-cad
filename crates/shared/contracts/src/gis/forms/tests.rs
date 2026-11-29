use super::*;

fn field(id: &str, key: &str) -> FormItem {
    FormItem::Field(FormField::new(id, key))
}

fn form(items: Vec<FormItem>) -> ProjectForm {
    ProjectForm {
        withdrawn: false,
        id: "bina".into(),
        name: "Bina".into(),
        layer: "yapi".into(),
        draft: FormBody {
            revision: 1,
            items,
            ..Default::default()
        },
        releases: Vec::new(),
        enforce: false,
        comments: Vec::new(),
    }
}

#[test]
fn an_action_names_an_extensions_tool_and_pins_its_extension() {
    // docs/adr/8057 §12: `ext.<eklenti>.<araç>` in the extension's lower case letters, digits and hyphens.
    for ok in [
        "attributes.calculate",
        "ext.tr.ornek.vitrin.taks",
        "ext.tr.ornek.imar-denetim.ada-parsel-yaz",
    ] {
        assert!(action_tool_ok(ok), "{ok}");
    }
    for bad in [
        "ext.tr.taks",
        "ext.Tr.Ornek.x.taks",
        "ext.tr.ornek.vitrin.taks-",
        "ext.tr..vitrin.taks",
        "https://ornek.org/x",
        "attributes-calculate.x",
    ] {
        assert!(!action_tool_ok(bad), "{bad}");
    }
    assert!(action_tool_ok(&format!("ext.tr.{}.taks", "a".repeat(63))));
    assert!(!action_tool_ok(&format!("ext.tr.{}.taks", "a".repeat(64))));
    assert_eq!(
        action_tool_extension("ext.tr.ornek.imar-denetim.taks"),
        Some("tr.ornek.imar-denetim")
    );
    assert_eq!(action_tool_extension("attributes.calculate"), None);
    let pin = ExtensionPin {
        extension: "tr.ornek.vitrin".into(),
        version: "1.0.1".into(),
        digest: format!("sha256:{}", "ab".repeat(32)),
    };
    assert!(extension_pin_ok(&pin, Some("ext.tr.ornek.vitrin.taks")));
    assert!(!extension_pin_ok(&pin, Some("ext.tr.ornek.baska.taks")));
    assert!(!extension_pin_ok(&pin, Some("attributes.calculate")));
    assert!(!extension_pin_ok(&pin, None));
    for (version, digest) in [
        ("", pin.digest.clone()),
        ("1.0 beta", pin.digest.clone()),
        ("1.0.1", "sha256:AB".into()),
        ("1.0.1", format!("md5:{}", "ab".repeat(32))),
    ] {
        let bad = ExtensionPin {
            version: version.into(),
            digest,
            ..pin.clone()
        };
        assert!(
            !extension_pin_ok(&bad, Some("ext.tr.ornek.vitrin.taks")),
            "{bad:?}"
        );
    }
    // In a body: a pin on its tool passes, on another extension's tool or a step it is refused; the JSON is
    // camelCase and left out without a pin.
    let action =
        |tool: Option<&str>, kind: ActionKind, pin: Option<ExtensionPin>| FormItem::Action {
            id: "taks".into(),
            label: "TAKS hesapla".into(),
            kind,
            tool: tool.map(str::to_owned),
            step: (kind == ActionKind::Step).then(|| "Gönder".to_owned()),
            runs: ActionRuns::Auto,
            pin,
            visible_when: None,
        };
    let body = |item: FormItem| FormBody {
        revision: 1,
        items: vec![item],
        ..Default::default()
    };
    let pinned = action(
        Some("ext.tr.ornek.vitrin.taks"),
        ActionKind::Tool,
        Some(pin.clone()),
    );
    assert_eq!(body_problem(&body(pinned.clone())), None);
    let json = serde_json::to_value(&pinned).unwrap();
    assert_eq!(json["pin"]["extension"], "tr.ornek.vitrin");
    assert_eq!(
        serde_json::from_value::<FormItem>(json).unwrap(),
        pinned,
        "it reads back"
    );
    let plain = action(Some("ext.tr.ornek.vitrin.taks"), ActionKind::Tool, None);
    assert!(serde_json::to_value(&plain).unwrap().get("pin").is_none());
    for refused in [
        action(
            Some("ext.tr.ornek.baska.taks"),
            ActionKind::Tool,
            Some(pin.clone()),
        ),
        action(None, ActionKind::Step, Some(pin.clone())),
    ] {
        let problem = body_problem(&body(refused)).expect("refused");
        assert!(
            problem.contains("sabitlemesi geçersiz") || problem.contains("hedefi"),
            "{problem}"
        );
    }
}

#[test]
fn a_related_item_names_each_action_once() {
    let related = |actions: Option<Vec<RelatedAction>>| FormBody {
        revision: 1,
        items: vec![FormItem::Related {
            id: "sayaclar".into(),
            label: None,
            layer: "sayac".into(),
            field: "bina".into(),
            visible_when: None,
            view: RelatedView::List,
            columns: Vec::new(),
            min: None,
            max: None,
            actions,
        }],
        ..Default::default()
    };
    assert_eq!(body_problem(&related(None)), None);
    assert_eq!(body_problem(&related(Some(Vec::new()))), None);
    assert_eq!(
        body_problem(&related(Some(vec![
            RelatedAction::Link,
            RelatedAction::Delete
        ]))),
        None
    );
    assert_eq!(
        body_problem(&related(Some(vec![
            RelatedAction::Link,
            RelatedAction::Link
        ])))
        .as_deref(),
        Some("“sayaclar” öğesinin eylemleri birer kez yazılır.")
    );
    // Written as the form's JSON: absent when none, kept when empty.
    let none = serde_json::to_value(&related(None).items[0]).unwrap();
    assert!(none.get("actions").is_none());
    let empty = serde_json::to_value(&related(Some(Vec::new())).items[0]).unwrap();
    assert_eq!(empty["actions"], serde_json::json!([]));
    assert_eq!(related_offers(None), &RelatedAction::DEFAULT);
}

#[test]
fn a_body_s_shape_is_checked() {
    let ok = form(vec![FormItem::Tab {
        id: "genel".into(),
        label: "Genel".into(),
        items: vec![field("durum", "Durum"), field("kat", "Kat")],
        visible_when: None,
    }]);
    assert_eq!(forms_problem(std::slice::from_ref(&ok)), None);
    // A tab beside a field at the top.
    let mixed = form(vec![
        field("durum", "Durum"),
        FormItem::Tab {
            id: "t".into(),
            label: "T".into(),
            items: vec![],
            visible_when: None,
        },
    ]);
    assert!(
        body_problem(&mixed.draft)
            .unwrap()
            .contains("yalnız sekmeler")
    );
    // The same id twice.
    let twice = form(vec![field("a", "A"), field("a", "B")]);
    assert!(body_problem(&twice.draft).unwrap().contains("iki kez"));
    // A tab inside a group.
    let deep = form(vec![FormItem::Group {
        across: false,
        id: "g".into(),
        label: None,
        columns: None,
        visible_when: None,
        collapsed: false,
        items: vec![FormItem::Tab {
            id: "t".into(),
            label: "T".into(),
            items: vec![],
            visible_when: None,
        }],
    }]);
    assert!(
        body_problem(&deep.draft)
            .unwrap()
            .contains("yalnız formun üstünde")
    );
}

#[test]
fn a_release_keeps_its_digest_and_its_number() {
    let mut f = form(vec![field("durum", "Durum")]);
    f.releases.push(FormRelease {
        fields: None,
        version: 1,
        digest: body_digest(&f.draft),
        body: f.draft.clone(),
        note: None,
    });
    f.enforce = true;
    assert_eq!(forms_problem(std::slice::from_ref(&f)), None);
    // A changed body breaks its digest.
    let mut tampered = f.clone();
    tampered.releases[0].body.revision = 2;
    assert!(forms_problem(&[tampered]).unwrap().contains("özeti"));
    // Enforcing needs a release.
    let mut early = f.clone();
    early.releases.clear();
    assert!(forms_problem(&[early]).unwrap().contains("yayınlanmadan"));
    assert_eq!(f.bound_keys(), ["Durum"]);
}

#[test]
fn the_json_is_the_documented_one() {
    let f = form(vec![FormItem::Group {
        across: false,
        id: "g".into(),
        label: Some("Genel".into()),
        columns: Some(2),
        visible_when: None,
        collapsed: false,
        items: vec![FormItem::Field(FormField {
            required_when: Some("Durum = 'review'".into()),
            ..FormField::new("not", "Not")
        })],
    }]);
    let json = serde_json::to_value(&f).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "id": "bina", "name": "Bina", "layer": "yapi",
            "draft": {"revision": 1, "items": [{
                "type": "group", "id": "g", "label": "Genel", "columns": 2,
                "items": [{"type": "field", "id": "not", "field": "Not", "requiredWhen": "Durum = 'review'"}]
            }]}
        })
    );
    let back: ProjectForm = serde_json::from_value(json).unwrap();
    assert_eq!(back, f);
}
