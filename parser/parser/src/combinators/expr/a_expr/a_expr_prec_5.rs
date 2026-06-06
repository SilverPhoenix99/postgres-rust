enum RhsResult {
    Between(bool, ExprNode, ExprNode),
    SimilarTo(ExprNode, Option<ExprNode>),
}

pub(super) fn a_expr_prec_5(ctx: &mut ParserContext, lhs: ExprNode) -> PrecResult {

    /*
        All %nonassoc(5):
              TODO a_expr ( NOT )? IN '(' SelectStmt ')'
            | TODO a_expr ( NOT )? ILIKE a_expr ( ESCAPE a_expr )?
            | TODO a_expr ( NOT )? LIKE a_expr ( ESCAPE a_expr )?
            | a_expr ( NOT )? BETWEEN ( ASYMMETRIC | SYMMETRIC )? b_expr AND a_expr
            | a_expr ( NOT )? SIMILAR TO a_expr ( ESCAPE a_expr )?
    */

    if matches!(ctx.stream_mut().peek_n::<3>(), Ok(
        [Keyword(Kw::Not), Keyword(Between), _]
        | [Keyword(Between), ..]
        | [Keyword(Kw::Not), Keyword(Similar), Keyword(To)]
        | [Keyword(Similar), Keyword(To), ..]
    )) {
        let (not, rhs) = prec_wrap!(ctx, lhs,
            seq!(
                Kw::Not.optional(),
                alt!(between_rhs_expr, similar_to_rhs_expr)
            )
        );

        let expr = match rhs {
            RhsResult::Between(symmetric, lower_bound, upper_bound) => {

                let expr = BetweenExpr::new(lhs, lower_bound, upper_bound)
                    .with_symmetric(symmetric);

                if not.is_some() {
                    ExprNode::NotBetween(expr.into())
                }
                else {
                    ExprNode::Between(expr.into())
                }
            },
            RhsResult::SimilarTo(pattern, escape) => {

                let mut expr = SimilarToExpr::new(lhs, pattern);
                expr.set_escape(escape);

                if not.is_some() {
                    ExprNode::NotSimilarTo(expr.into())
                }
                else {
                    ExprNode::SimilarTo(expr.into())
                }

            },
        };

        return Ok(expr)
    }

    Err(Ok(lhs))
}

fn between_rhs_expr(ctx: &mut ParserContext) -> scan::Result<RhsResult> {

    /*
        BETWEEN ( ASYMMETRIC | SYMMETRIC )? b_expr AND a_expr
    */

    let (_, symmetric, lhs, _, rhs) = seq!(
        Between,
        alt!(Asymmetric, Symmetric).optional(),
        b_expr,
        And,
        a_expr_prec(6)
    ).parse(ctx)?;

    let symmetric = symmetric == Some(Symmetric);

    Ok(RhsResult::Between(symmetric, lhs, rhs))
}

fn similar_to_rhs_expr(ctx: &mut ParserContext) -> scan::Result<RhsResult> {

    /*
        SIMILAR TO a_expr ( ESCAPE a_expr )?
    */

    let (_, _, lhs, rhs) = seq!(
        Similar,
        To,
        a_expr_prec(6),
        seq!(Escape, a_expr_prec(6)).optional()
    ).parse(ctx)?;

    let rhs = rhs.map(|(_, esc)| esc);

    Ok(RhsResult::SimilarTo(lhs, rhs))
}

use super::a_expr_prec;
use super::prec_wrap;
use super::PrecResult;
use crate::alt;
use crate::combinators::core::Combinator;
use crate::combinators::expr::b_expr;
use crate::context::ParserContext;
use crate::seq;
use pg_ast::{BetweenExpr, ExprNode, SimilarToExpr};
use pg_lexer::Keyword as Kw;
use pg_lexer::Keyword::Asymmetric;
use pg_lexer::Keyword::Between;
use pg_lexer::Keyword::Similar;
use pg_lexer::Keyword::Symmetric;
use pg_lexer::Keyword::To;
use pg_lexer::Keyword::{And, Escape};
use pg_parser_core::scan;
use pg_parser_core::stream::TokenValue::Keyword;
