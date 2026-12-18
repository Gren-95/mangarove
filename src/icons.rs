//! The icons, from Bootstrap Icons, built into the binary.

/// The SVG of `assets/icons/<name>.svg`, ready for a page.
macro_rules! icon {
    ($name:literal) => {
        maud::Html::from_already_escaped_const(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/", $name, ".svg")))
    };
}
