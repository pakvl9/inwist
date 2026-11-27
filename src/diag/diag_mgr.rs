use super::diagnosis::*;

pub struct Diag {
    code:        DiagCode,
    sev:         Severity,
    msg:         String,
    annotations: Vec<Annotation>,
    note:        Option<Note>,
    help:        Option<Help>,
}

impl Diag {
    pub fn new(code: DiagCode, msg: String, sev: Severity, annotations: 
         Vec<Annotation>, note: Option<Note>, help: Option<Help>) -> Self {
        Self {
            code:        code,
            sev:         sev,
            msg:         msg,
            annotations: annotations,
            note:        note,
            help:        help,
        }
    }
}

pub struct DiagMgr {
    diags: Vec<Diag>,
}

impl DiagMgr {
    pub fn new() -> Self {
        Self {
            diags: Vec::new(),
        }
    }

    pub fn add(&mut self, diag: Diag) {
        self.diags.push(diag);
    }

    pub fn diagnostics(&self) -> &[Diag] {
        &self.diags
    }

    pub fn has_errors() {}
}