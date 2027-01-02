//! Symbolic transformations for Axiom's [`Expression`] trees.
//!
//! Parsing `2/9` preserves the division.
//! The simplifier will be able to replace it with a single rational constant.

#[doc(inline)]
pub use axiom_expression::Expression;
