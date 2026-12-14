use imara_diff::{Algorithm, InternedInput};

/// Holds all the changes performed on the file
#[derive(Debug, Clone)]
pub struct Diff {
    pub changes: Vec<Difference>
}

/// Tells the type of the change, the line and what changed
#[derive(Debug, Clone)]
pub enum Difference {
    Add(u32, String),
    Remove(u32, String)
}

impl Diff {
    /// Compares two strings and returns a vec of differences using the Histogram algorithm
    /// Tokenizes line by line, so changes include the whole line
    pub fn scan(before: &str, after: &str) -> Self {
        let input = InternedInput::new(before, after);
        let mut diff = imara_diff::Diff::compute(Algorithm::Histogram, &input);
        let mut changes = Vec::new();

        diff.postprocess_lines(&input);

        for hunk in diff.hunks() {
            for index in hunk.before {
                let line_num = index + 1;
                let token = input.before[index as usize];
                changes.push(Difference::Remove(line_num, input.interner[token].to_string()));
            }

            for index in hunk.after {
                let line_num = index + 1;
                let token = input.after[index as usize];
                changes.push(Difference::Add(line_num, input.interner[token].to_string()));
            }
        }

        Self {
            changes
        }
    }
}