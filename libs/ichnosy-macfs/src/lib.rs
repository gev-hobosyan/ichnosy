pub mod fs_event;
pub mod fse_system;
pub mod fs_error;
pub mod fs_state;
pub mod event;

use crate::fs_error::FSError;
use crate::fse_system::FSESystem;

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use super::*;

    #[test]
    fn test_objc2() {
        unsafe {
            let (tx, rx) = mpsc::channel();
            
            let fse_system: Result<FSESystem, FSError> = FSESystem::new(vec![
                "/Users/gevorghobosyan/ichnosy-tests".to_string()
            ], rx);

            fse_system.unwrap().watch(|event| {
                println!("Printed from another crate: {:?}", event);

                Ok(())
            }).unwrap();
        }
    }
}
