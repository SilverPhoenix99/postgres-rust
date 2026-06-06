#[derive(Debug, Clone, Eq, PartialEq)]
pub struct SimilarToExpr {
    expression: ExprNode,
    pattern: ExprNode,
    escape: Option<ExprNode>,
}

impl SimilarToExpr {

    pub fn new(expression: ExprNode, pattern: ExprNode) -> Self {
        Self {
            expression,
            pattern,
            escape: None,
        }
    }

    pub fn expression(&self) -> &ExprNode {
        &self.expression
    }

    pub fn pattern(&self) -> &ExprNode {
        &self.pattern
    }

    pub fn set_escape(&mut self, escape: Option<ExprNode>) -> &mut Self {
        self.escape = escape;
        self
    }

    pub fn with_escape(mut self, escape: ExprNode) -> Self {
        self.escape = Some(escape);
        self
    }

    pub fn escape(&self) -> Option<&ExprNode> {
        self.escape.as_ref()
    }
}

use crate::ExprNode;
