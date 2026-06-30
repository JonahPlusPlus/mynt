pub use function_example_macros::html;

#[derive(Debug)]
pub struct HtmlElement {
    pub tag: HtmlTag,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<HtmlChild>,
}

#[derive(Debug)]
pub enum HtmlChild {
    Element(HtmlElement),
    Raw(String),
}

def_tags! {
    /// HTML Tag variants
    #[derive(Debug)]
    #[non_exhaustive]
    pub enum HtmlTag {
        Address = "address",
        Article = "article",
        Aside = "aside",
        Audio = "audio",
        Body = "body",
        Bold = "b",
        Blockquote = "blockquote",
        Button = "button",
        Canvas = "canvas",
        Cite = "cite",
        Code = "code",
        Deleted = "del",
        Definition = "dfn",
        DescList = "dl",
        DescDetails = "dd",
        DescTerm = "dt",
        Div = "div",
        Emphasis = "em",
        Figcaption = "figcaption",
        Figure = "figure",
        Footer = "footer",
        Head = "head",
        Header = "header",
        Heading1 = "h1",
        Heading2 = "h2",
        Heading3 = "h3",
        Heading4 = "h4",
        Heading5 = "h5",
        Heading6 = "h6",
        HeadingGroup = "hgroup",
        HorizontalRule = "hr",
        Html = "html",
        Iframe = "iframe",
        Image = "img",
        InlineQuote = "q",
        Input = "input",
        Inserted = "ins",
        Italic = "i",
        Keyboard = "kbd",
        Label = "label",
        LineBreak = "br",
        Link = "a",
        ListItem = "li",
        Main = "main",
        Mark = "mark",
        Meter = "meter",
        Navigation = "nav",
        NoScript = "noscript",
        OrderedList = "ol",
        Paragraph = "p",
        Preformatted = "pre",
        Section = "section",
        Small = "small",
        Span = "span",
        Strong = "strong",
        Subscript = "sub",
        Superscript = "sup",
        Table = "table",
        TableBody = "tbody",
        TableCaption = "caption",
        TableCell = "td",
        TableColumn = "col",
        TableColumnGroup = "colgroup",
        TableFooter = "tfoot",
        TableHeader = "thead",
        TableHeaderCell = "th",
        TableRow = "tr",
        TextArea = "textarea",
        UnorderedList = "ul",
        Video = "video",
    }
}

#[derive(Debug)]
pub struct UnknownTagError;

impl std::fmt::Display for UnknownTagError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "encountered an unknown HTML tag")
    }
}

impl std::error::Error for UnknownTagError {}

#[macro_export]
macro_rules! def_tags {
    {
        $( #[$outer_attrs:meta] )*
        $vis:vis enum $name:ident {
            $(
                $( #[$inner_attrs:meta] )*
                $var:ident = $tag:literal
            ),* $(,)?
        }
    } => {
        $( #[$outer_attrs] )*
        $vis enum $name {
            $(
                $( #[$inner_attrs] )*
                $var
            ),*
        }

        impl $name {
            pub fn to_str(self) -> &'static str {
                match self {
                    $(
                        Self::$var => $tag
                    ),*
                }
            }
        }

        impl std::str::FromStr for $name {
            type Err = $crate::UnknownTagError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $(
                        $tag => Result::Ok(Self::$var),
                    )*
                    _ => Result::Err($crate::UnknownTagError)
                }
            }
        }
    };
}
