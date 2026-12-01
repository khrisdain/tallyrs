//! Counting logic for tallyrs.

/// Totals for one piece of text.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub lines: usize,
    pub words: usize,
    pub chars: usize,
    pub bytes: usize,
}

impl Counts {
    pub fn add(&mut self, other: Counts) {
        self.lines += other.lines;
        self.words += other.words;
        self.chars += other.chars;
        self.bytes += other.bytes;
    }
}

/// Counts like `wc`: lines are newline characters, words are runs of non-whitespace.

pub fn count(text: &str) -> Counts {
    if text.is_empty() {
        return Counts::default();
    }
    counts {
        lines: text.matches('\n').count(),
        words: text.split_whitespace().count(),
        chars: text.chars().count(),
        bytes: text.len(), 
    }
        
        
}
    
