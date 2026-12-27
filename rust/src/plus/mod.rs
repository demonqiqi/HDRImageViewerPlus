//! Local extensions to the tagged Rust viewer.
mod inspector;
pub(crate) mod portable;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Options {
    pub(crate) sections: inspector::Sections,
    pub(crate) double_click_zoom: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            sections: Default::default(),
            double_click_zoom: true,
        }
    }
}

impl Options {
    pub(crate) fn read(&mut self, key: &str, value: &str) {
        match key {
            "double_click_zoom" => self.double_click_zoom = value != "false",
            "inspector_sections" => {
                if let Ok(bits) = value.parse() {
                    self.sections = inspector::Sections(bits);
                }
            }
            _ => {}
        }
    }
}

// Append Plus keys to the existing settings snapshot and reuse its atomic writer.
impl std::fmt::Display for Options {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "inspector_sections={}", self.sections.0)?;
        writeln!(f, "double_click_zoom={}", self.double_click_zoom)
    }
}
