#[derive(Debug, Clone, Eq, PartialEq)]
pub struct BetweenExpr {
    expression: ExprNode,
    symmetric: bool,
    lower_bound: ExprNode,
    upper_bound: ExprNode,
}

impl BetweenExpr {

    pub fn new(expression: ExprNode, lower_bound: ExprNode, upper_bound: ExprNode) -> Self {
        Self {
            expression,
            symmetric: false,
            lower_bound,
            upper_bound,
        }
    }

    pub fn expression(&self) -> &ExprNode {
        &self.expression
    }

    pub fn set_symmetric(&mut self, symmetric: bool) -> &mut Self {
        self.symmetric = symmetric;
        self
    }

    pub fn with_symmetric(mut self, symmetric: bool) -> Self {
        self.symmetric = symmetric;
        self
    }

    pub fn is_symmetric(&self) -> bool {
        self.symmetric
    }

    pub fn lower_bound(&self) -> &ExprNode {
        &self.lower_bound
    }

    pub fn upper_bound(&self) -> &ExprNode {
        &self.upper_bound
    }

    pub fn bounds(&self) -> (&ExprNode, &ExprNode) {
        (&self.lower_bound, &self.upper_bound)
    }
}

use crate::ExprNode;
