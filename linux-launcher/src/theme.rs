use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub bg: [u8; 3],
    pub sidebar: [u8; 3],
    pub card: [u8; 3],
    pub input: [u8; 3],
    pub border: [u8; 3],
    pub accent: [u8; 3],
    pub text: [u8; 3],
    pub text_dim: [u8; 3],
    pub is_dark: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Ember,
    Obsidian,
    Zinc,
    Emerald,
    Crimson,
    Violet,
    Paper,
    Chalk,
}

impl Default for Theme {
    fn default() -> Self {
        Self::Ember
    }
}

impl Theme {
    pub const ALL: [Theme; 8] = [
        Theme::Ember,
        Theme::Obsidian,
        Theme::Zinc,
        Theme::Emerald,
        Theme::Crimson,
        Theme::Violet,
        Theme::Paper,
        Theme::Chalk,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Theme::Ember => "Ember",
            Theme::Obsidian => "Obsidian",
            Theme::Zinc => "Zinc",
            Theme::Emerald => "Emerald",
            Theme::Crimson => "Crimson",
            Theme::Violet => "Violet",
            Theme::Paper => "Paper",
            Theme::Chalk => "Chalk",
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Theme::Ember => Palette {
                bg: [14, 14, 16],
                sidebar: [10, 10, 12],
                card: [22, 22, 26],
                input: [16, 16, 20],
                border: [38, 38, 44],
                accent: [249, 115, 22],
                text: [245, 245, 247],
                text_dim: [156, 163, 175],
                is_dark: true,
            },
            Theme::Obsidian => Palette {
                bg: [11, 15, 24],
                sidebar: [7, 10, 17],
                card: [18, 24, 38],
                input: [13, 18, 29],
                border: [38, 49, 72],
                accent: [59, 130, 246],
                text: [241, 245, 249],
                text_dim: [148, 163, 184],
                is_dark: true,
            },
            Theme::Zinc => Palette {
                bg: [24, 24, 27],
                sidebar: [18, 18, 21],
                card: [34, 34, 39],
                input: [20, 20, 24],
                border: [58, 58, 66],
                accent: [161, 161, 170],
                text: [250, 250, 250],
                text_dim: [161, 161, 170],
                is_dark: true,
            },
            Theme::Emerald => Palette {
                bg: [10, 18, 15],
                sidebar: [7, 13, 11],
                card: [16, 28, 23],
                input: [12, 22, 18],
                border: [32, 56, 46],
                accent: [16, 185, 129],
                text: [236, 253, 245],
                text_dim: [134, 175, 158],
                is_dark: true,
            },
            Theme::Crimson => Palette {
                bg: [20, 11, 14],
                sidebar: [14, 8, 10],
                card: [31, 17, 22],
                input: [24, 13, 17],
                border: [62, 32, 42],
                accent: [225, 29, 72],
                text: [255, 241, 242],
                text_dim: [190, 142, 154],
                is_dark: true,
            },
            Theme::Violet => Palette {
                bg: [16, 13, 26],
                sidebar: [11, 9, 19],
                card: [25, 20, 41],
                input: [19, 15, 31],
                border: [52, 42, 82],
                accent: [139, 92, 246],
                text: [245, 243, 255],
                text_dim: [167, 158, 196],
                is_dark: true,
            },
            Theme::Paper => Palette {
                bg: [245, 245, 248],
                sidebar: [234, 235, 240],
                card: [255, 255, 255],
                input: [255, 255, 255],
                border: [208, 210, 220],
                accent: [234, 88, 12],
                text: [20, 20, 24],
                text_dim: [95, 100, 112],
                is_dark: false,
            },
            Theme::Chalk => Palette {
                bg: [248, 246, 240],
                sidebar: [238, 234, 224],
                card: [255, 254, 250],
                input: [255, 255, 255],
                border: [214, 208, 196],
                accent: [79, 70, 229],
                text: [28, 25, 23],
                text_dim: [108, 102, 94],
                is_dark: false,
            },
        }
    }
}
