//! The DOM turndown walks: an arena tree built by html5ever (standing in for
//! domino, the parser turndown uses under Node), with the DOM queries and
//! mutations turndown and its GFM plugin make, and domino's `outerHTML`.
use html5ever::interface::tree_builder::{ElementFlags, NodeOrText, QuirksMode, TreeSink};
use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::{ns, Attribute, QualName};
use std::borrow::Cow;
use std::cell::{Ref, RefCell};

pub type Id = usize;

#[derive(Debug)]
pub enum Kind {
    Document,
    Fragment,
    Doctype,
    Element {
        name: QualName,
        /// Qualified attribute names (`xlink:href`) and values, in order.
        attrs: Vec<(String, String)>,
        /// A `template`'s content fragment.
        template: Option<Id>,
    },
    Text(String),
    Comment(String),
    Pi,
}

#[derive(Debug)]
pub struct Node {
    pub kind: Kind,
    pub parent: Option<Id>,
    pub first: Option<Id>,
    pub last: Option<Id>,
    pub prev: Option<Id>,
    pub next: Option<Id>,
}

#[derive(Debug, Default)]
pub struct Dom {
    pub nodes: Vec<Node>,
}

impl Dom {
    fn add(&mut self, kind: Kind) -> Id {
        self.nodes.push(Node {
            kind,
            parent: None,
            first: None,
            last: None,
            prev: None,
            next: None,
        });
        self.nodes.len() - 1
    }

    /// Detach `id` from its parent.
    pub fn detach(&mut self, id: Id) {
        let (parent, prev, next) = {
            let node = &self.nodes[id];
            (node.parent, node.prev, node.next)
        };
        let Some(parent) = parent else { return };
        match prev {
            Some(prev) => self.nodes[prev].next = next,
            None => self.nodes[parent].first = next,
        }
        match next {
            Some(next) => self.nodes[next].prev = prev,
            None => self.nodes[parent].last = prev,
        }
        let node = &mut self.nodes[id];
        node.parent = None;
        node.prev = None;
        node.next = None;
    }

    pub fn append(&mut self, parent: Id, child: Id) {
        self.detach(child);
        let last = self.nodes[parent].last;
        self.nodes[child].parent = Some(parent);
        self.nodes[child].prev = last;
        match last {
            Some(last) => self.nodes[last].next = Some(child),
            None => self.nodes[parent].first = Some(child),
        }
        self.nodes[parent].last = Some(child);
    }

    pub fn insert_before(&mut self, sibling: Id, child: Id) {
        self.detach(child);
        let parent = self.nodes[sibling].parent.expect("sibling has a parent");
        let prev = self.nodes[sibling].prev;
        self.nodes[child].parent = Some(parent);
        self.nodes[child].prev = prev;
        self.nodes[child].next = Some(sibling);
        self.nodes[sibling].prev = Some(child);
        match prev {
            Some(prev) => self.nodes[prev].next = Some(child),
            None => self.nodes[parent].first = Some(child),
        }
    }

    pub fn children(&self, id: Id) -> Vec<Id> {
        let mut out = Vec::new();
        let mut child = self.nodes[id].first;
        while let Some(current) = child {
            out.push(current);
            child = self.nodes[current].next;
        }
        out
    }

    pub fn element_children(&self, id: Id) -> Vec<Id> {
        self.children(id)
            .into_iter()
            .filter(|&child| self.is_element(child))
            .collect()
    }

    pub fn parent(&self, id: Id) -> Option<Id> {
        self.nodes[id].parent
    }
    pub fn first_child(&self, id: Id) -> Option<Id> {
        self.nodes[id].first
    }
    pub fn next_sibling(&self, id: Id) -> Option<Id> {
        self.nodes[id].next
    }
    pub fn previous_sibling(&self, id: Id) -> Option<Id> {
        self.nodes[id].prev
    }

    /// `lastElementChild`.
    pub fn last_element_child(&self, id: Id) -> Option<Id> {
        let mut child = self.nodes[id].last;
        while let Some(current) = child {
            if self.is_element(current) {
                return Some(current);
            }
            child = self.nodes[current].prev;
        }
        None
    }

    pub fn is_element(&self, id: Id) -> bool {
        matches!(self.nodes[id].kind, Kind::Element { .. })
    }

    pub fn is_text(&self, id: Id) -> bool {
        matches!(self.nodes[id].kind, Kind::Text(_))
    }

    /// `nodeType`: 1 element, 3 text, 8 comment, 9 document, 10 doctype,
    /// 11 fragment, 7 processing instruction.
    pub fn node_type(&self, id: Id) -> u8 {
        match self.nodes[id].kind {
            Kind::Element { .. } => 1,
            Kind::Text(_) => 3,
            Kind::Pi => 7,
            Kind::Comment(_) => 8,
            Kind::Document => 9,
            Kind::Doctype => 10,
            Kind::Fragment => 11,
        }
    }

    /// `nodeName`: an HTML element's upper-cased tag name, a foreign
    /// element's qualified name, `#text` and so on.
    pub fn node_name(&self, id: Id) -> String {
        match &self.nodes[id].kind {
            Kind::Element { name, .. } => {
                let qualified = match &name.prefix {
                    Some(prefix) => format!("{}:{}", prefix, name.local),
                    None => name.local.to_string(),
                };
                if name.ns == ns!(html) {
                    qualified.to_ascii_uppercase()
                } else {
                    qualified
                }
            }
            Kind::Text(_) => "#text".into(),
            Kind::Comment(_) => "#comment".into(),
            Kind::Document => "#document".into(),
            Kind::Fragment => "#document-fragment".into(),
            Kind::Doctype => "html".into(),
            Kind::Pi => "#pi".into(),
        }
    }

    /// `getElementsByTagName(tag).length > 0` for an upper-case HTML tag.
    pub fn has_descendant_named(&self, id: Id, tags: &[&str]) -> bool {
        let mut stack: Vec<Id> = self.children(id);
        while let Some(current) = stack.pop() {
            if let Kind::Element { name, .. } = &self.nodes[current].kind {
                let matched = if name.ns == ns!(html) {
                    tags.iter().any(|tag| tag.eq_ignore_ascii_case(&name.local))
                } else {
                    tags.iter().any(|tag| *tag == &*name.local)
                };
                if matched {
                    return true;
                }
                stack.extend(self.children(current));
            }
        }
        false
    }

    pub fn get_attribute(&self, id: Id, attribute: &str) -> Option<&str> {
        match &self.nodes[id].kind {
            Kind::Element { name, attrs, .. } => {
                // HTML elements match attribute names ASCII case-insensitively.
                let html = name.ns == ns!(html);
                attrs
                    .iter()
                    .find(|(key, _)| if html { key.eq_ignore_ascii_case(attribute) } else { key == attribute })
                    .map(|(_, value)| value.as_str())
            }
            _ => None,
        }
    }

    pub fn has_attribute(&self, id: Id, attribute: &str) -> bool {
        self.get_attribute(id, attribute).is_some()
    }

    /// `textContent` (text descendants; a template's content is not a child).
    pub fn text_content(&self, id: Id) -> String {
        let mut out = String::new();
        self.collect_text(id, &mut out);
        out
    }

    fn collect_text(&self, id: Id, out: &mut String) {
        if let Kind::Text(text) = &self.nodes[id].kind {
            out.push_str(text);
            return;
        }
        if matches!(self.nodes[id].kind, Kind::Comment(_)) {
            return;
        }
        let mut child = self.nodes[id].first;
        while let Some(current) = child {
            self.collect_text(current, out);
            child = self.nodes[current].next;
        }
    }

    pub fn text(&self, id: Id) -> &str {
        match &self.nodes[id].kind {
            Kind::Text(text) => text,
            _ => "",
        }
    }

    pub fn set_text(&mut self, id: Id, data: String) {
        if let Kind::Text(text) = &mut self.nodes[id].kind {
            *text = data;
        }
    }

    /// The first element in document order below `root` whose `id` is `value`.
    pub fn element_by_id(&self, root: Id, value: &str) -> Option<Id> {
        let mut stack = vec![root];
        while let Some(current) = stack.pop() {
            if self.is_element(current) && self.get_attribute(current, "id") == Some(value) {
                return Some(current);
            }
            let mut children = self.children(current);
            children.reverse();
            stack.extend(children);
        }
        None
    }

    /// The first descendant element of `root` whose local name is `local`
    /// (`querySelector(local)` for an HTML tag).
    pub fn query_selector(&self, root: Id, local: &str) -> Option<Id> {
        let mut stack: Vec<Id> = self.children(root);
        stack.reverse();
        while let Some(current) = stack.pop() {
            if let Kind::Element { name, .. } = &self.nodes[current].kind {
                if name.ns == ns!(html) && &*name.local == local {
                    return Some(current);
                }
            }
            let mut children = self.children(current);
            children.reverse();
            stack.extend(children);
        }
        None
    }

    // ---- `outerHTML` (domino's serializer) ----

    pub fn outer_html(&self, id: Id) -> String {
        let mut out = String::new();
        self.serialize(id, None, &mut out);
        out
    }

    fn serialize(&self, id: Id, parent_local: Option<&str>, out: &mut String) {
        match &self.nodes[id].kind {
            Kind::Element { name, attrs, template } => {
                let tag = match &name.prefix {
                    Some(prefix) if name.ns != ns!(html) => format!("{}:{}", prefix, name.local),
                    _ => name.local.to_string(),
                };
                out.push('<');
                out.push_str(&tag);
                for (key, value) in attrs {
                    out.push(' ');
                    out.push_str(key);
                    out.push_str("=\"");
                    for c in value.chars() {
                        match c {
                            '&' => out.push_str("&amp;"),
                            '"' => out.push_str("&quot;"),
                            '\u{a0}' => out.push_str("&nbsp;"),
                            c => out.push(c),
                        }
                    }
                    out.push('"');
                }
                out.push('>');
                let html = name.ns == ns!(html);
                if html && VOID_ELEMENTS.contains(&&*name.local) {
                    return;
                }
                if html && matches!(&*name.local, "pre" | "textarea" | "listing") {
                    if let Some(first) = self.nodes[id].first {
                        if self.text(first).starts_with('\n') {
                            out.push('\n');
                        }
                    }
                }
                let local = name.local.to_string();
                let content = template.unwrap_or(id);
                let mut child = self.nodes[content].first;
                while let Some(current) = child {
                    self.serialize(current, html.then_some(local.as_str()), out);
                    child = self.nodes[current].next;
                }
                out.push_str("</");
                out.push_str(&tag);
                out.push('>');
            }
            Kind::Text(text) => {
                let raw = matches!(
                    parent_local,
                    Some("style" | "script" | "xmp" | "iframe" | "noembed" | "noframes" | "plaintext" | "noscript")
                );
                if raw {
                    out.push_str(text);
                } else {
                    for c in text.chars() {
                        match c {
                            '&' => out.push_str("&amp;"),
                            '<' => out.push_str("&lt;"),
                            '>' => out.push_str("&gt;"),
                            '\u{a0}' => out.push_str("&nbsp;"),
                            c => out.push(c),
                        }
                    }
                }
            }
            Kind::Comment(text) => {
                out.push_str("<!--");
                out.push_str(text);
                out.push_str("-->");
            }
            Kind::Document | Kind::Fragment => {
                let mut child = self.nodes[id].first;
                while let Some(current) = child {
                    self.serialize(current, None, out);
                    child = self.nodes[current].next;
                }
            }
            Kind::Doctype => out.push_str("<!DOCTYPE html>"),
            Kind::Pi => {}
        }
    }
}

/// domino's serializer void elements.
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "basefont", "bgsound", "br", "col", "embed", "frame", "hr", "img", "input",
    "keygen", "link", "menuitem", "meta", "param", "source", "track", "wbr",
];

// ---- parsing ----

struct Sink {
    dom: RefCell<Dom>,
    document: Id,
}

impl Sink {
    fn append_text(&self, parent: Id, text: &str) {
        let mut dom = self.dom.borrow_mut();
        if let Some(last) = dom.nodes[parent].last {
            if let Kind::Text(existing) = &mut dom.nodes[last].kind {
                existing.push_str(text);
                return;
            }
        }
        let node = dom.add(Kind::Text(text.to_owned()));
        dom.append(parent, node);
    }
}

impl TreeSink for Sink {
    type Handle = Id;
    type Output = (Dom, Id);
    type ElemName<'a> = Ref<'a, QualName>;

    fn finish(self) -> Self::Output {
        (self.dom.into_inner(), self.document)
    }
    fn parse_error(&self, _msg: Cow<'static, str>) {}
    fn get_document(&self) -> Id {
        self.document
    }
    fn elem_name<'a>(&'a self, target: &'a Id) -> Ref<'a, QualName> {
        Ref::map(self.dom.borrow(), |dom| match &dom.nodes[*target].kind {
            Kind::Element { name, .. } => name,
            _ => panic!("not an element"),
        })
    }
    fn create_element(&self, name: QualName, attrs: Vec<Attribute>, flags: ElementFlags) -> Id {
        let mut dom = self.dom.borrow_mut();
        let template = flags.template.then(|| dom.add(Kind::Fragment));
        let attrs = attrs
            .into_iter()
            .map(|attribute| {
                let key = match &attribute.name.prefix {
                    Some(prefix) => format!("{}:{}", prefix, attribute.name.local),
                    None => attribute.name.local.to_string(),
                };
                (key, attribute.value.to_string())
            })
            .collect();
        dom.add(Kind::Element { name, attrs, template })
    }
    fn create_comment(&self, text: StrTendril) -> Id {
        self.dom.borrow_mut().add(Kind::Comment(text.to_string()))
    }
    fn create_pi(&self, _target: StrTendril, _data: StrTendril) -> Id {
        self.dom.borrow_mut().add(Kind::Pi)
    }
    fn append(&self, parent: &Id, child: NodeOrText<Id>) {
        match child {
            NodeOrText::AppendNode(node) => self.dom.borrow_mut().append(*parent, node),
            NodeOrText::AppendText(text) => self.append_text(*parent, &text),
        }
    }
    fn append_based_on_parent_node(&self, element: &Id, prev_element: &Id, child: NodeOrText<Id>) {
        if self.dom.borrow().nodes[*element].parent.is_some() {
            self.append_before_sibling(element, child);
        } else {
            self.append(prev_element, child);
        }
    }
    fn append_doctype_to_document(&self, _name: StrTendril, _public: StrTendril, _system: StrTendril) {
        let mut dom = self.dom.borrow_mut();
        let node = dom.add(Kind::Doctype);
        dom.append(self.document, node);
    }
    fn get_template_contents(&self, target: &Id) -> Id {
        match &self.dom.borrow().nodes[*target].kind {
            Kind::Element { template: Some(contents), .. } => *contents,
            _ => panic!("not a template"),
        }
    }
    fn same_node(&self, x: &Id, y: &Id) -> bool {
        x == y
    }
    fn set_quirks_mode(&self, _mode: QuirksMode) {}
    fn append_before_sibling(&self, sibling: &Id, new_node: NodeOrText<Id>) {
        let mut dom = self.dom.borrow_mut();
        match new_node {
            NodeOrText::AppendNode(node) => dom.insert_before(*sibling, node),
            NodeOrText::AppendText(text) => {
                if let Some(prev) = dom.nodes[*sibling].prev {
                    if let Kind::Text(existing) = &mut dom.nodes[prev].kind {
                        existing.push_str(&text);
                        return;
                    }
                }
                let node = dom.add(Kind::Text(text.to_string()));
                dom.insert_before(*sibling, node);
            }
        }
    }
    fn add_attrs_if_missing(&self, target: &Id, attrs: Vec<Attribute>) {
        let mut dom = self.dom.borrow_mut();
        if let Kind::Element { attrs: existing, .. } = &mut dom.nodes[*target].kind {
            for attribute in attrs {
                let key = attribute.name.local.to_string();
                if !existing.iter().any(|(name, _)| *name == key) {
                    existing.push((key, attribute.value.to_string()));
                }
            }
        }
    }
    fn remove_from_parent(&self, target: &Id) {
        self.dom.borrow_mut().detach(*target);
    }
    fn reparent_children(&self, node: &Id, new_parent: &Id) {
        let mut dom = self.dom.borrow_mut();
        for child in dom.children(*node) {
            dom.append(*new_parent, child);
        }
    }
}

/// Parse a complete HTML document; returns the tree and its document node.
pub fn parse_document(html: &str) -> (Dom, Id) {
    let mut dom = Dom::default();
    let document = dom.add(Kind::Document);
    let sink = Sink {
        dom: RefCell::new(dom),
        document,
    };
    html5ever::parse_document(sink, Default::default()).one(html)
}
