use crate::base::*;

pub struct Annotation {
    span:       Span,
    label:      String,
    is_primary: bool,
}

impl Annotation {
    pub fn new(span: Span, label: String, is_primary: bool) -> Self {
        Self {
            span:       span,
            label:      label,
            is_primary: is_primary,
        }
    }
}

pub struct Help {
    msg: String,
}

impl Help {
    pub fn new(msg: String) -> Self {
        Self {
            msg: msg,
        }
    }
}

pub struct Note {
    msg: String,
}

impl Note {
    pub fn new(msg: String) -> Self {
        Self {
            msg: msg,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagCode {
    ErrUnexpectedToken,
    ErrExpectedExpr,
    ErrUnclosedStrLit,
    ErrUnclosedCharLit,
    ErrIncorrectCharLitLen,
    ErrIntSuffixForFloat,
    ErrRedefinition,

    WarUnusedVar,
    WarLossPrecision,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Severity {
    Error,
    Warning,
}