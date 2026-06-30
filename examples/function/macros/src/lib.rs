use mynt::*;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{parse::Parse, spanned::Spanned};

mynt_macro!(html => html_impl);

fn html_impl(input: TokenStream) -> TokenStream {
    let tags: Tags = syn::parse2(input).unwrap_or_quit();

    if tags.0.is_empty() {
        bail!("expected an HTML tag");
    }

    let mut output = TokenStream::new();
    let mut node_stack: Vec<Node> = vec![];
    for tag in tags.0 {
        match tag {
            Tag::Open(open_tag) => {
                let node = Node::new(open_tag.ident, open_tag.attrs);
                match open_tag.slash {
                    Some(_) => match node_stack.last_mut() {
                        Some(last) => {
                            last.children.extend(quote! {
                                ::function_example::HtmlChild::Element(#node),
                            });
                        }
                        None => {
                            node.to_tokens(&mut output);
                        }
                    },
                    None => node_stack.push(node),
                }
            }
            Tag::Close(close_tag) => {
                let Some(peek) = node_stack.last() else {
                    error!(close_tag.span() => "no opening tag");
                    continue;
                };

                if peek.ident != close_tag.ident {
                    error!(close_tag.span() => "does not match opening tag {}", peek.ident);
                    continue;
                }

                let node = node_stack.pop().unwrap();

                match node_stack.last_mut() {
                    Some(last) => last.children.extend(quote! {
                        ::function_example::HtmlChild::Element(#node),
                    }),
                    None => node.to_tokens(&mut output),
                }
            }
            Tag::Raw(lit_str) => match node_stack.last_mut() {
                Some(last) => {
                    last.children.extend(quote! {
                        ::function_example::HtmlChild::Raw(::std::string::ToString::to_string(#lit_str)),
                    });
                }
                None => {
                    error!(lit_str.span() => "not inside of a tag");
                }
            },
        }
    }

    if let Some(last) = node_stack.last() {
        error!(last.span() => "unclosed tag");
    }

    output
}

struct Node {
    ident: syn::Ident,
    attrs: Attributes,
    children: TokenStream,
}

impl Node {
    fn new(ident: syn::Ident, attrs: Attributes) -> Self {
        Node {
            ident: ident,
            attrs: attrs,
            children: TokenStream::new(),
        }
    }
}

impl ToTokens for Node {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self {
            ident,
            attrs,
            children,
        } = self;

        let tag_str = ident.to_string();
        let attr_names = attrs.0.iter().map(|attr| {
            let name = attr.name.to_string();
            quote! {
                ::std::string::ToString::to_string(#name)
            }
        });
        let attr_values = attrs.0.iter().map(|attr| {
            let value = &attr.value;
            quote! {
                ::std::string::ToString::to_string(#value)
            }
        });

        tokens.extend(quote! {
            ::function_example::HtmlElement {
                tag: <::function_example::HtmlTag as ::std::str::FromStr>::from_str(#tag_str).expect("not a valid tag"),
                attributes: ::std::vec![#((#attr_names, #attr_values)),*],
                children: ::std::vec![#children]
            }
        });
    }
}

struct Tags(Vec<Tag>);

impl Parse for Tags {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut tags = vec![];

        while !input.is_empty() {
            tags.push(input.parse()?);
        }

        Ok(Self(tags))
    }
}

enum Tag {
    Open(OpenTag),
    Close(CloseTag),
    Raw(syn::LitStr),
}

impl Parse for Tag {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        if input.peek(syn::Token![<]) {
            if input.peek2(syn::Token![/]) {
                Ok(Self::Close(input.parse()?))
            } else {
                Ok(Self::Open(input.parse()?))
            }
        } else {
            Ok(Self::Raw(input.parse()?))
        }
    }
}

struct OpenTag {
    _lt: syn::Token![<],
    ident: syn::Ident,
    attrs: Attributes,
    slash: Option<syn::Token![/]>,
    _gt: syn::Token![>],
}

impl Parse for OpenTag {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(Self {
            _lt: input.parse()?,
            ident: input.parse()?,
            attrs: input.parse()?,
            slash: input.parse()?,
            _gt: input.parse()?,
        })
    }
}

struct CloseTag {
    lt: syn::Token![<],
    slash: syn::Token![/],
    ident: syn::Ident,
    gt: syn::Token![>],
}

impl ToTokens for CloseTag {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Self {
            lt,
            slash,
            ident,
            gt,
        } = self;
        tokens.extend(quote! {
            #lt #slash #ident #gt
        });
    }
}

impl Parse for CloseTag {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(Self {
            lt: input.parse()?,
            slash: input.parse()?,
            ident: input.parse()?,
            gt: input.parse()?,
        })
    }
}

struct Attributes(Vec<Attribute>);

impl Parse for Attributes {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let mut attrs = vec![];

        loop {
            if input.peek(syn::Token![>]) || input.peek(syn::Token![/]) {
                break;
            }

            attrs.push(input.parse()?);
        }

        Ok(Self(attrs))
    }
}

struct Attribute {
    name: syn::Ident,
    _eq: syn::Token![=],
    value: syn::LitStr,
}

impl Parse for Attribute {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        Ok(Self {
            name: input.parse()?,
            _eq: input.parse()?,
            value: input.parse()?,
        })
    }
}
