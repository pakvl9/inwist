use crate::base::*;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct File {
    name:   String,
    src:    String,
    line_s: Vec<u32>,
}

impl File {
    pub fn new(name: impl Into<String>, src: impl Into<String>) -> Self {
        let mut line_s = vec![0];
        let content = src.into();

        let mut pos = 0u32;

        // char в расте занимает от 1 до 4 байт
        for i in content.chars() {
            pos += i.len_utf8() as u32;

            if i == '\n' {
                line_s.push(pos);
            }
        } 

        Self {
            name: name.into(),
            src:  content,
            line_s: line_s,
        }
    }

    pub fn src(&self) -> &String {
        &self.src
    }
    pub fn name(&self) -> &String {
        &self.name
    }
}

pub struct SrcMgr {
    files: Vec<File>,
}

impl SrcMgr {
    pub fn new() -> Self{
        Self {
            files: Vec::new(),
        }
    }

    pub fn add(&mut self, name: impl Into<String>, src: impl Into<String>) -> FileId {
        let file: File = File::new(name, src);
        self.files.push(file);

        FileId((self.files.len() - 1) as u32)
    }

    pub fn get(&self, id: FileId) -> Option<&File> {
        self.files.iter().nth(id.0 as usize)
    }

    pub fn loc(&self, pos: Pos) -> Option<Loc> {
        let file = self.get(pos.file_id)?;

        // В Расте char занимает от 1 до 4 байт, если не первый байт чтобы не было паники
        if !file.src.is_char_boundary(pos.offset as usize) {
            return None;
        }

        let mut it = 0usize;

        // ..in file.line_s забирает владение вектором line_s
        // iter() позволяет перебрать элементы не забирая его во владение
        // поэтому &i, потому что iter возвращает ссылки
        for (idx, &i) in file.line_s.iter().enumerate() {
            if i > pos.offset {
                break;
            }

            it = idx;
        }

        // не нужно в текущей реализации
        //if it == u32::MAX && !file.line_s.is_empty() {
        //    it = (file.line_s.len() - 1) as u32;
        //}

        let line = it as u32 + 1;
        let col  = pos.offset - file.line_s[it];

        Some(Loc{line, col})
    }

    pub fn line_content(&self, pos: Pos) -> Option<&str> {
        let file = self.get(pos.file_id)?;
        let line = self.loc(pos)?.line as usize;

        let line_start = *file.line_s.get(line - 1)? as usize;
        let line_end   = if line < file.line_s.len() {
            file.line_s[line] as usize - 1
        } else {
            file.src.len()
        };

        file.src.get(line_start..line_end)
    }
}