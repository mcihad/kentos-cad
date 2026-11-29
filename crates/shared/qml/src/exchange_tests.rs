//! The crate's `exchange_tests` (kept in their own file; plan/bakim.md BK-40).

#[test]
fn qml_does_what_the_profile_says() {
    let wrong = kentos_formats::style_exchange::check("qml", &|renderer, kinds| {
        let w = super::write(renderer, &[], kinds, &|_| None);
        let back = super::read(&w.xml)
            .ok()
            .map(|r| r.renderer)
            .filter(|r| !r.is_null());
        (w.lost, back)
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
}
