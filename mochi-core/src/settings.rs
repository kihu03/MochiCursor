use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pet {
    #[default]
    Cat,
    Corgi,
}
impl Pet {
    pub const ALL: [Self; 2] = [Self::Cat, Self::Corgi];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Coat {
    Cream,
    Ginger,
    Calico,
    Grey,
    Black,
}
impl Coat {
    pub const ALL: [Self; 5] = [
        Self::Cream,
        Self::Ginger,
        Self::Calico,
        Self::Grey,
        Self::Black,
    ];
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Size {
    Tiny,
    Mini,
    Small,
    Medium,
    Large,
}
impl Size {
    pub const ALL: [Self; 5] = [
        Self::Tiny,
        Self::Mini,
        Self::Small,
        Self::Medium,
        Self::Large,
    ];
    pub fn pixels(self) -> f32 {
        match self {
            Self::Tiny => 18.,
            Self::Mini => 26.,
            Self::Small => 36.,
            Self::Medium => crate::DEFAULT_SCALE,
            Self::Large => 64.,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub pet: Pet,
    pub coat: Coat,
    pub size: Size,
    pub outline: bool,
    pub laser: bool,
    /// Go its own way over the screen instead of following the dot.
    pub roam: bool,
    pub startup: bool,
    pub sound: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            pet: Pet::Cat,
            coat: Coat::Ginger,
            size: Size::Medium,
            outline: false,
            laser: true,
            roam: false,
            startup: false,
            sound: true,
        }
    }
}
impl Settings {
    pub fn decode(bytes: Option<&[u8]>) -> Self {
        bytes
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or_default()
    }
    pub fn encode(&self) -> Vec<u8> {
        serde_json::to_vec_pretty(self).expect("settings have only enums and booleans")
    }
}
