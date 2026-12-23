//! Solid island finishes. Mirrored by studio/src/lib/islandFinishes.ts.

pub struct Finish {
    pub id: &'static str,
    pub bg: &'static str,
    pub fg: &'static str,
    pub muted: &'static str,
    pub accent: &'static str,
    pub light: bool,
}

const FINISHES: [Finish; 10] = [
    Finish {
        id: "pearl",
        bg: "#E8EAED",
        fg: "#15181C",
        muted: "#555A62",
        accent: "#2F3A48",
        light: true,
    },
    Finish {
        id: "sand",
        bg: "#E6DCCB",
        fg: "#1D1710",
        muted: "#5E5344",
        accent: "#8A5A2B",
        light: true,
    },
    Finish {
        id: "sage",
        bg: "#D3DCCF",
        fg: "#141A13",
        muted: "#4C574A",
        accent: "#3F6B4B",
        light: true,
    },
    Finish {
        id: "blush",
        bg: "#F1DEDB",
        fg: "#1F1313",
        muted: "#6B5150",
        accent: "#A5485A",
        light: true,
    },
    Finish {
        id: "slate",
        bg: "#1E252E",
        fg: "#F3F6FA",
        muted: "#9DA9B8",
        accent: "#9CC3F0",
        light: false,
    },
    Finish {
        id: "ocean",
        bg: "#08212A",
        fg: "#EEFAFC",
        muted: "#8DB4BF",
        accent: "#5FD3DE",
        light: false,
    },
    Finish {
        id: "espresso",
        bg: "#211712",
        fg: "#FBF4EE",
        muted: "#BFA897",
        accent: "#E0B58A",
        light: false,
    },
    Finish {
        id: "wine",
        bg: "#2C0F18",
        fg: "#FFF3F5",
        muted: "#D0A3AE",
        accent: "#F0899D",
        light: false,
    },
    Finish {
        id: "plum",
        bg: "#1E152B",
        fg: "#F8F4FF",
        muted: "#B5A5CC",
        accent: "#BDA0F5",
        light: false,
    },
    Finish {
        id: "olive",
        bg: "#1D2013",
        fg: "#F8F9EF",
        muted: "#B3B899",
        accent: "#CBD86A",
        light: false,
    },
];

pub fn find(theme: &str) -> Option<&'static Finish> {
    FINISHES.iter().find(|f| f.id == theme)
}

/// The original island themes that are one solid color. Same values as resolve_colors in island.rs.
const CLASSIC_SOLIDS: [(&str, &str, bool); 9] = [
    ("graphite", "#1B1B20", false),
    ("titanium", "#242427", false),
    ("midnight", "#0B1220", false),
    ("forest", "#0B1914", false),
    ("sunset", "#231215", false),
    ("rose", "#2B1822", false),
    ("peach", "#2B1F18", false),
    ("sakura", "#2E1E28", false),
    ("paper", "#F3F2EC", true),
];

/// A finish as a flat color, for widget cards and the taskbar.
pub struct Surface {
    pub id: &'static str,
    pub bg: &'static str,
    pub light: bool,
}

pub fn surface(theme: &str) -> Option<Surface> {
    if let Some(f) = find(theme) {
        return Some(Surface {
            id: f.id,
            bg: f.bg,
            light: f.light,
        });
    }
    CLASSIC_SOLIDS
        .iter()
        .find(|(id, _, _)| *id == theme)
        .map(|&(id, bg, light)| Surface { id, bg, light })
}

/// Light finishes need dark ink, dark tints and darker accents.
pub fn is_light(theme: &str) -> bool {
    theme == "paper" || find(theme).is_some_and(|f| f.light)
}
