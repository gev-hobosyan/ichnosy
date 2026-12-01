mod fs_event;
mod fse_system;

use std::sync::Mutex;
use crate::fse_system::FSESystem;

#[derive(Debug)]
struct State {
    string: Mutex<String>
}

fn main() {
    unsafe {
        let state = State {
            string: Mutex::new("test".to_string()),
        };

        let fse_system = FSESystem::new(state, vec![
            "/Users/gevorghobosyan/ichnosy-tests".to_string()
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_objc2() {
        main()
    }
}
