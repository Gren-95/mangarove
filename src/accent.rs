//! The accent colour (setting "accent"): yellow, another ready colour, or the reader's own. Yellow is
//! web/tailwind.css as it is; any other comes as a small stylesheet with shades worked out for each
//! theme, so that text on it and next to it stays readable.

/// The ready colours, in the order offered: the fill of buttons and the obi in the dark theme.
/// The settings page draws their swatches from the same values (`.swatch` in web/tailwind.css).
pub const READY: [(&str, &str); 8] = [
    ("yellow", "f2cf5b"),
    ("orange", "f5a25d"),
    ("red", "f28b82"),
    ("pink", "f48fc4"),
    ("purple", "c3a6f7"),
    ("blue", "7db4f7"),
    ("teal", "5fd0c0"),
    ("green", "8fd47e"),
];

/// The least contrast of text (WCAG 2.2, 1.4.3) and of marks such as chart bars (1.4.11).
const TEXT: f64 = 4.5;
const MARKS: f64 = 3.0;

/// The backgrounds of a theme, from web/tailwind.css, and the dark text used on light fills.
struct Theme {
    backgrounds: [Rgb; 3],
    dark_text: Rgb,
}

const DARK: Theme = Theme { backgrounds: [rgb(0x171a27), rgb(0x1f2334), rgb(0x2b3047)], dark_text: rgb(0x171a27) };
const LIGHT: Theme = Theme { backgrounds: [rgb(0xf5f4ef), rgb(0xffffff), rgb(0xe9e7df)], dark_text: rgb(0x1b1d27) };
const BLACK: Theme = Theme { backgrounds: [rgb(0x000000), rgb(0x0e0f14), rgb(0x1c1e27)], dark_text: rgb(0x000000) };
const RUSTIC: Theme = Theme { backgrounds: [rgb(0x2b1915), rgb(0x37221d), rgb(0x4a3029)], dark_text: rgb(0x20110d) };
const EMERALD: Theme = Theme { backgrounds: [rgb(0x1f4b3e), rgb(0x265747), rgb(0x2e6150)], dark_text: rgb(0x0f241d) };
/// The themes chosen by name that differ from dark, and whether they are light.
const NAMED: [(&str, &Theme, bool); 4] =
    [("light", &LIGHT, true), ("black", &BLACK, false), ("rustic", &RUSTIC, false), ("emerald", &EMERALD, false)];
const WHITE: Rgb = rgb(0xffffff);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgb([f64; 3]);

const fn rgb(hex: u32) -> Rgb {
    Rgb([((hex >> 16) & 0xff) as f64 / 255.0, ((hex >> 8) & 0xff) as f64 / 255.0, (hex & 0xff) as f64 / 255.0])
}

impl Rgb {
    /// Six hex digits, with or without `#`.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.trim_start_matches('#');
        (digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit())).then(|| u32::from_str_radix(digits, 16).ok().map(rgb))?
    }

    fn hex(self) -> String {
        let [r, g, b] = self.0.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
        format!("#{r:02x}{g:02x}{b:02x}")
    }

    /// Relative luminance, as WCAG counts it.
    fn luminance(self) -> f64 {
        let [r, g, b] = self.0.map(|c| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    pub fn contrast(self, other: Rgb) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// The same hue and colourfulness, lighter (above 0) or darker, in OKLab, where steps of
    /// lightness look even. Colours past what a screen shows are pulled in.
    fn lightened(self, by: f64) -> Rgb {
        let [l, a, b] = oklab(self);
        from_oklab([(l + by).clamp(0.0, 1.0), a, b])
    }

    /// The nearest shade, lighter or darker as `lighter` says, that has `least` contrast with every
    /// one of `backgrounds`; black or white when none does.
    fn readable_on(self, backgrounds: &[Rgb], least: f64, lighter: bool) -> Rgb {
        let enough = |c: Rgb| backgrounds.iter().all(|b| c.contrast(*b) >= least);
        if enough(self) {
            return self;
        }
        let step = if lighter { 0.01 } else { -0.01 };
        let fallback = if lighter { WHITE } else { rgb(0) };
        (1..=100).map(|n| self.lightened(step * n as f64)).find(|c| enough(*c)).unwrap_or(fallback)
    }
}

fn oklab(colour: Rgb) -> [f64; 3] {
    let [r, g, b] = colour.0.map(|c| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) });
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    ]
}

fn from_oklab([l, a, b]: [f64; 3]) -> Rgb {
    let l_ = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let m_ = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let s_ = (l - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    let linear = [
        4.0767416621 * l_ - 3.3077115913 * m_ + 0.2309699292 * s_,
        -1.2684380046 * l_ + 2.6097574011 * m_ - 0.3413193965 * s_,
        -0.0041960863 * l_ - 0.7034186147 * m_ + 1.7076147010 * s_,
    ];
    Rgb(linear.map(|c| {
        let c = c.clamp(0.0, 1.0);
        if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
    }))
}

/// The shades of one accent in one theme, under the names web/tailwind.css uses.
#[derive(Debug)]
pub struct Shades {
    pub brand: Rgb,
    pub on_brand: Rgb,
    pub highlight: Rgb,
    pub series: Rgb,
}

impl Shades {
    fn of(base: Rgb, theme: &Theme, light: bool) -> Self {
        // The fill keeps the chosen colour where it can: text on it is dark or white, whichever reads
        // better, and only when neither reads well enough does the fill itself move.
        let dark_text = base.contrast(theme.dark_text) >= base.contrast(WHITE);
        let on_brand = if dark_text { theme.dark_text } else { WHITE };
        let brand = base.readable_on(&[on_brand], TEXT, dark_text);
        // As text and marks on the page: lighter on dark themes, darker on the light one.
        let highlight = base.readable_on(&theme.backgrounds[..2], TEXT, !light);
        let series = base.readable_on(&theme.backgrounds, MARKS, !light);
        Self { brand, on_brand, highlight, series }
    }

    fn css(&self) -> String {
        format!(
            "--color-brand: {}; --color-on-brand: {}; --color-highlight: {}; --color-series: {};",
            self.brand.hex(),
            self.on_brand.hex(),
            self.highlight.hex(),
            self.series.hex()
        )
    }
}

/// The accent chosen: the key of a ready colour, or six hex digits of the reader's own.
pub fn base_of(key: &str) -> Option<Rgb> {
    READY.iter().find(|(name, _)| *name == key).map_or_else(|| Rgb::parse(key), |(_, hex)| Rgb::parse(hex))
}

/// Whether the chosen colour itself had to change for text on it to read well.
pub fn adjusted(base: Rgb) -> bool {
    std::iter::once(&DARK).chain(NAMED.iter().map(|(_, theme, _)| *theme)).any(|theme| Shades::of(base, theme, false).brand != base)
}

/// The stylesheet of an accent other than yellow.
pub fn stylesheet(key: &str) -> Option<String> {
    let base = base_of(key).filter(|_| key != "yellow")?;
    let accent = "html[data-accent][data-theme]";
    let (dark, light) = (Shades::of(base, &DARK, false), Shades::of(base, &LIGHT, true));
    let named: String = NAMED
        .iter()
        .map(|(name, theme, is_light)| format!("{accent}[data-theme=\"{name}\"] {{ {} }}\n", Shades::of(base, theme, *is_light).css()))
        .collect();
    let note = if adjusted(base) { "#accent-adjusted { display: block; }\n" } else { "" };
    Some(format!(
        "{accent} {{ {} }}\n{named}@media (prefers-color-scheme: light) {{ {accent}[data-theme=\"system\"] {{ {} }} }}\n{note}",
        dark.css(),
        light.css()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_theme(base: Rgb) -> Vec<(&'static str, Shades, &'static Theme)> {
        let named = NAMED.iter().map(|(name, theme, is_light)| (*name, Shades::of(base, theme, *is_light), *theme));
        std::iter::once(("dark", Shades::of(base, &DARK, false), &DARK)).chain(named).collect()
    }

    #[test]
    fn every_ready_colour_reads_well_in_every_theme() {
        for (name, hex) in READY {
            let base = Rgb::parse(hex).expect("a ready colour");
            assert!(!adjusted(base), "{name} is used as it is");
            for (theme, shades, colours) in every_theme(base) {
                assert!(shades.on_brand.contrast(shades.brand) >= TEXT, "{name} {theme}: text on the fill");
                for background in &colours.backgrounds[..2] {
                    assert!(shades.highlight.contrast(*background) >= TEXT, "{name} {theme}: text in the accent");
                }
                for background in &colours.backgrounds {
                    assert!(shades.series.contrast(*background) >= MARKS, "{name} {theme}: chart bars");
                }
            }
        }
    }

    #[test]
    fn any_colour_of_the_readers_own_is_made_readable() {
        for hex in ["000000", "ffffff", "808080", "1a237e", "ffff00", "ff0000", "00ff00", "0000ff", "7a5600", "17ab9c"] {
            let base = Rgb::parse(hex).expect("a colour");
            for (theme, shades, colours) in every_theme(base) {
                assert!(shades.on_brand.contrast(shades.brand) >= TEXT, "{hex} {theme}: text on the fill");
                assert!(
                    colours.backgrounds[..2].iter().all(|b| shades.highlight.contrast(*b) >= TEXT),
                    "{hex} {theme}: text in the accent"
                );
            }
        }
        assert!(!adjusted(Rgb::parse("ffff00").expect("a colour")), "a bright colour is kept");
        assert!(adjusted(Rgb::parse("808080").expect("a colour")), "a middle grey must move");
    }

    #[test]
    fn yellow_is_the_stylesheet_itself_and_others_get_one() {
        assert_eq!(stylesheet("yellow"), None);
        assert_eq!(stylesheet("not-a-colour"), None);
        let blue = stylesheet("blue").expect("blue");
        assert!(blue.contains("--color-brand: #7db4f7"));
        assert!(stylesheet("3a7bd5").is_some() && stylesheet("#3a7bd5").is_some());
    }

    #[test]
    fn hex_is_read_and_written_back() {
        assert_eq!(Rgb::parse("#F2cf5b").map(Rgb::hex).as_deref(), Some("#f2cf5b"));
        assert_eq!(Rgb::parse("f2cf5").map(Rgb::hex), None);
        assert_eq!(rgb(0x7db4f7).lightened(0.0).hex(), "#7db4f7");
    }
}
