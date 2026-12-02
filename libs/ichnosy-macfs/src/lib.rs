mod fs_event;
mod fse_system;
mod fs_error;
mod fs_state;
mod event;

use std::sync::Mutex;
use crate::fs_error::FSError;
use crate::fse_system::FSESystem;

fn main() {
    unsafe {
        let fse_system: Result<FSESystem, FSError> = FSESystem::new(vec![
            "/Users/gevorghobosyan/ichnosy-tests".to_string()
        ]);

        fse_system.unwrap().watch(|event| {
            println!("Printed from another crate: {:?}", event);

            Ok(())
        }).unwrap();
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
