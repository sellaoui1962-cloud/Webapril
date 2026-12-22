//! Arena-based DOM. Nodes are addressed by [`NodeId`], so there are no
//! reference cycles and dropping a deep tree cannot overflow the stack.
//! A `NodeId` is only meaningful for the document that created it.

use awv_core::AwvError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(Hash)]
pub struct NodeId(usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeData {
    Document,
    Doctype(String),
    Element {
        name: String,
        attributes: Vec<Attribute>,
    },
    Text(String),
    Comment(String),
}

#[derive(Debug, Clone)]
pub struct Node {
    data: NodeData,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

impl Node {
    pub fn data(&self) -> &NodeData {
        &self.data
    }
    pub fn parent(&self) -> Option<NodeId> {
        self.parent
    }
    pub fn children(&self) -> &[NodeId] {
        &self.children
    }
}

/// Owns every node. Detached nodes stay allocated until the document drops.
#[derive(Debug, Clone)]
pub struct Document {
    nodes: Vec<Node>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new()
    }
}

fn has_delimiter(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_ascii_whitespace() || c == '/' || c == '>')
}

impl Document {
    pub fn new() -> Self {
        Self {
            nodes: vec![Node {
                data: NodeData::Document,
                parent: None,
                children: Vec::new(),
            }],
        }
    }

    pub fn root(&self) -> NodeId {
        NodeId(0)
    }

    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.0)
    }

    pub fn children(&self, id: NodeId) -> &[NodeId] {
        self.node(id).map_or(&[], |n| n.children.as_slice())
    }

    pub fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.node(id).and_then(|n| n.parent)
    }

    fn create(&mut self, data: NodeData) -> NodeId {
        self.nodes.push(Node {
            data,
            parent: None,
            children: Vec::new(),
        });
        NodeId(self.nodes.len() - 1)
    }

    pub fn create_element(&mut self, name: &str) -> Result<NodeId, AwvError> {
        if !name.starts_with(|c: char| c.is_ascii_alphabetic()) || has_delimiter(name) {
            return Err(AwvError::InvalidName(name.to_string()));
        }
        Ok(self.create(NodeData::Element {
            name: name.to_ascii_lowercase(),
            attributes: Vec::new(),
        }))
    }

    pub fn create_text(&mut self, text: &str) -> NodeId {
        self.create(NodeData::Text(text.to_string()))
    }

    pub fn create_comment(&mut self, text: &str) -> NodeId {
        self.create(NodeData::Comment(text.to_string()))
    }

    pub fn create_doctype(&mut self, name: &str) -> NodeId {
        self.create(NodeData::Doctype(name.to_string()))
    }

    /// Moves `child` to the end of `parent`'s children.
    pub fn append_child(&mut self, parent: NodeId, child: NodeId) -> Result<(), AwvError> {
        self.check_insert(parent, child)?;
        self.detach(child)?;
        self.nodes[parent.0].children.push(child);
        self.nodes[child.0].parent = Some(parent);
        Ok(())
    }

    /// Moves `child` so that it sits immediately before `reference`.
    pub fn insert_before(&mut self, child: NodeId, reference: NodeId) -> Result<(), AwvError> {
        let parent = self
            .parent(reference)
            .ok_or(AwvError::InvalidOperation("reference has no parent"))?;
        if child == reference {
            return Ok(());
        }
        self.check_insert(parent, child)?;
        self.detach(child)?;
        let at = self.nodes[parent.0]
            .children
            .iter()
            .position(|&c| c == reference)
            .ok_or(AwvError::InvalidOperation("reference is not a child"))?;
        self.nodes[parent.0].children.insert(at, child);
        self.nodes[child.0].parent = Some(parent);
        Ok(())
    }

    fn check_insert(&self, parent: NodeId, child: NodeId) -> Result<(), AwvError> {
        let p = self.node(parent).ok_or(AwvError::InvalidNodeId)?;
        let c = self.node(child).ok_or(AwvError::InvalidNodeId)?;
        if !matches!(p.data, NodeData::Document | NodeData::Element { .. }) {
            return Err(AwvError::InvalidOperation("parent cannot have children"));
        }
        if matches!(c.data, NodeData::Document) {
            return Err(AwvError::InvalidOperation("document cannot be a child"));
        }
        let mut cursor = Some(parent);
        while let Some(id) = cursor {
            if id == child {
                return Err(AwvError::InvalidOperation("insertion would create a cycle"));
            }
            cursor = self.parent(id);
        }
        Ok(())
    }

    /// Removes `id` from its parent. A node without a parent is left as is.
    pub fn detach(&mut self, id: NodeId) -> Result<(), AwvError> {
        if self.node(id).is_none() {
            return Err(AwvError::InvalidNodeId);
        }
        if let Some(parent) = self.nodes[id.0].parent.take() {
            self.nodes[parent.0].children.retain(|&c| c != id);
        }
        Ok(())
    }

    /// Appends text, merging with a trailing text node.
    pub fn append_text(&mut self, parent: NodeId, text: &str) -> Result<(), AwvError> {
        if let Some(&last) = self.children(parent).last() {
            if let NodeData::Text(existing) = &mut self.nodes[last.0].data {
                existing.push_str(text);
                return Ok(());
            }
        }
        let node = self.create_text(text);
        self.append_child(parent, node)
    }

    pub fn tag_name(&self, id: NodeId) -> Option<&str> {
        match &self.node(id)?.data {
            NodeData::Element { name, .. } => Some(name),
            _ => None,
        }
    }

    pub fn attributes(&self, id: NodeId) -> &[Attribute] {
        match self.node(id).map(|n| &n.data) {
            Some(NodeData::Element { attributes, .. }) => attributes,
            _ => &[],
        }
    }

    pub fn attribute(&self, id: NodeId, name: &str) -> Option<&str> {
        self.attributes(id)
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(name))
            .map(|a| a.value.as_str())
    }

    fn attributes_mut(&mut self, id: NodeId) -> Result<&mut Vec<Attribute>, AwvError> {
        match self.nodes.get_mut(id.0).map(|n| &mut n.data) {
            Some(NodeData::Element { attributes, .. }) => Ok(attributes),
            Some(_) => Err(AwvError::InvalidOperation("node is not an element")),
            None => Err(AwvError::InvalidNodeId),
        }
    }

    pub fn set_attribute(&mut self, id: NodeId, name: &str, value: &str) -> Result<(), AwvError> {
        if name.is_empty() || has_delimiter(name) || name.chars().skip(1).any(|c| c == '=') {
            return Err(AwvError::InvalidName(name.to_string()));
        }
        let name = name.to_ascii_lowercase();
        let attributes = self.attributes_mut(id)?;
        match attributes.iter_mut().find(|a| a.name == name) {
            Some(a) => a.value = value.to_string(),
            None => attributes.push(Attribute {
                name,
                value: value.to_string(),
            }),
        }
        Ok(())
    }

    pub fn remove_attribute(&mut self, id: NodeId, name: &str) -> Result<(), AwvError> {
        self.attributes_mut(id)?
            .retain(|a| !a.name.eq_ignore_ascii_case(name));
        Ok(())
    }

    /// `start` and all its descendants in document order (iterative).
    pub fn descendants(&self, start: NodeId) -> Vec<NodeId> {
        let mut out = Vec::new();
        let mut stack = vec![start];
        while let Some(id) = stack.pop() {
            if self.node(id).is_some() {
                out.push(id);
                stack.extend(self.children(id).iter().rev().copied());
            }
        }
        out
    }

    pub fn elements_by_tag_name(&self, name: &str) -> Vec<NodeId> {
        self.descendants(self.root())
            .into_iter()
            .filter(|&id| {
                self.tag_name(id)
                    .is_some_and(|t| t.eq_ignore_ascii_case(name))
            })
            .collect()
    }

    pub fn text_content(&self, id: NodeId) -> String {
        self.descendants(id)
            .into_iter()
            .filter_map(|n| match self.node(n).map(Node::data) {
                Some(NodeData::Text(t)) => Some(t.as_str()),
                _ => None,
            })
            .collect()
    }
}
