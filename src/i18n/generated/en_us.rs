pub fn gettext(msg: &super::super::Message) -> &'static str {
    match msg {
        _ => "Untranslated",
    }
}
