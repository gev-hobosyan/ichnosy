use imara_diff::{Algorithm, InternedInput};

#[derive(Debug, Clone)]
pub struct Diff {
    pub changes: Vec<Difference>
}

#[derive(Debug, Clone)]
pub enum Difference {
    Add(u32, String),
    Remove(u32, String)
}

impl Diff {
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