//! Parser extensions and renderer options for the Redcarpet port.

/// Markdown extensions, matching Redcarpet's extension switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Extensions {
    pub no_intra_emphasis: bool,
    pub tables: bool,
    pub fenced_code_blocks: bool,
    pub autolink: bool,
    pub strikethrough: bool,
    pub underline: bool,
    pub space_after_headers: bool,
    pub superscript: bool,
    pub lax_spacing: bool,
    pub disable_indented_code_blocks: bool,
    pub highlight: bool,
    pub footnotes: bool,
    pub quote: bool,
}

impl Extensions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Enable extensions by Redcarpet names.
    pub fn from_names(names: &[&str]) -> Self {
        let mut ext = Self::default();
        for name in names {
            match *name {
                "no_intra_emphasis" => ext.no_intra_emphasis = true,
                "tables" => ext.tables = true,
                "fenced_code_blocks" | "fenced_code" => ext.fenced_code_blocks = true,
                "autolink" => ext.autolink = true,
                "strikethrough" => ext.strikethrough = true,
                "underline" => ext.underline = true,
                "space_after_headers" => ext.space_after_headers = true,
                "superscript" => ext.superscript = true,
                "lax_spacing" => ext.lax_spacing = true,
                "disable_indented_code_blocks" => ext.disable_indented_code_blocks = true,
                "highlight" => ext.highlight = true,
                "footnotes" => ext.footnotes = true,
                "quote" => ext.quote = true,
                _ => {}
            }
        }
        ext
    }

    pub fn with_no_intra_emphasis(mut self) -> Self {
        self.no_intra_emphasis = true;
        self
    }
    pub fn with_tables(mut self) -> Self {
        self.tables = true;
        self
    }
    pub fn with_fenced_code_blocks(mut self) -> Self {
        self.fenced_code_blocks = true;
        self
    }
    pub fn with_autolink(mut self) -> Self {
        self.autolink = true;
        self
    }
    pub fn with_strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }
    pub fn with_underline(mut self) -> Self {
        self.underline = true;
        self
    }
    pub fn with_space_after_headers(mut self) -> Self {
        self.space_after_headers = true;
        self
    }
    pub fn with_superscript(mut self) -> Self {
        self.superscript = true;
        self
    }
    pub fn with_lax_spacing(mut self) -> Self {
        self.lax_spacing = true;
        self
    }
    pub fn with_disable_indented_code_blocks(mut self) -> Self {
        self.disable_indented_code_blocks = true;
        self
    }
    pub fn with_highlight(mut self) -> Self {
        self.highlight = true;
        self
    }
    pub fn with_footnotes(mut self) -> Self {
        self.footnotes = true;
        self
    }
    pub fn with_quote(mut self) -> Self {
        self.quote = true;
        self
    }
}

/// HTML renderer options.
///
/// The default is safe: raw HTML is escaped, scripts are never shown and
/// dangerous URL schemes are blocked. Use [`RenderOptions::redcarpet_defaults`]
/// or disable `escape_html` when the input is trusted and raw HTML should pass
/// through like Redcarpet's classic HTML renderer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderOptions {
    pub escape_html: bool,
    pub filter_html: bool,
    pub no_images: bool,
    pub no_links: bool,
    pub no_styles: bool,
    pub safe_links_only: bool,
    pub with_toc_data: bool,
    pub hard_wrap: bool,
    pub prettify: bool,
    pub xhtml: bool,
    pub link_attributes: Vec<(String, String)>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            escape_html: true,
            filter_html: false,
            no_images: false,
            no_links: false,
            no_styles: false,
            safe_links_only: false,
            with_toc_data: false,
            hard_wrap: false,
            prettify: false,
            xhtml: false,
            link_attributes: Vec::new(),
        }
    }
}

impl RenderOptions {
    pub fn new() -> Self {
        Self::default()
    }

    /// Classic Redcarpet HTML behaviour: raw HTML passes through.
    pub fn redcarpet_defaults() -> Self {
        Self {
            escape_html: false,
            ..Self::default()
        }
    }

    pub fn with_escape_html(mut self, value: bool) -> Self {
        self.escape_html = value;
        self
    }
    pub fn with_filter_html(mut self, value: bool) -> Self {
        self.filter_html = value;
        self
    }
    pub fn with_no_images(mut self, value: bool) -> Self {
        self.no_images = value;
        self
    }
    pub fn with_no_links(mut self, value: bool) -> Self {
        self.no_links = value;
        self
    }
    pub fn with_no_styles(mut self, value: bool) -> Self {
        self.no_styles = value;
        self
    }
    pub fn with_safe_links_only(mut self, value: bool) -> Self {
        self.safe_links_only = value;
        self
    }
    pub fn with_toc_data(mut self, value: bool) -> Self {
        self.with_toc_data = value;
        self
    }
    pub fn with_hard_wrap(mut self, value: bool) -> Self {
        self.hard_wrap = value;
        self
    }
    pub fn with_prettify(mut self, value: bool) -> Self {
        self.prettify = value;
        self
    }
    pub fn with_xhtml(mut self, value: bool) -> Self {
        self.xhtml = value;
        self
    }
    pub fn with_link_attribute(
        mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        self.link_attributes.push((name.into(), value.into()));
        self
    }
    pub fn with_toc(mut self, value: bool) -> Self {
        self.with_toc_data = value;
        self
    }
}
