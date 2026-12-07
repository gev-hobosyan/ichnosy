pub mod app;
mod state;
pub mod error;

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::io::{stdout, Write};
    use std::sync::mpsc;
    use std::thread;
    use crossterm::event;
    use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
    use crate::app::Ichnosy;
    use crate::state::{Metadata, State};
    use crossterm::event::{Event as CEvent, KeyCode, KeyEventKind, KeyModifiers};

    #[test]
    fn test_app() {
        enable_raw_mode().unwrap();

        let (tx, rx) = mpsc::channel();

        let mut app = Ichnosy::new(vec![
            "/Users/gevorghobosyan/ichnosy-tests".to_string()
        ], rx, vec![]).unwrap();

        thread::spawn(move || {
            loop {
                if let CEvent::Key(key) = event::read().unwrap() {
                    if key.kind == KeyEventKind::Press {
                        match (key.code, key.modifiers) {
                            (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                                tx.send(false).unwrap();
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }
        });

        app.watch();

        disable_raw_mode().unwrap();

        stdout().flush().unwrap();

        app.compile();

        println!("{}", app.output());
    }

    //#[test]
    fn test_metadata_string() {
        let metadata = Metadata::new("beta-0.1".to_string(), "Test metadata".to_string(), "ichnosy-test/beta-0.1".to_string(), 0, HashMap::from_iter(vec![
            ("test.json".to_string(), "fn hello() {}".to_string()),
            ("test1.json".to_string(), "fn hello1() {}".to_string()),
            ("test2.json".to_string(), "fn hello2() {}".to_string()),
        ]));

        // let state = State::new();

        // println!("{}", state);
    }
}
