use std::io::{stdout, Write};
use std::sync::mpsc;
use std::{fs, thread};
use clap::Parser;
use crossterm::event;
use crossterm::event::{KeyCode, KeyEventKind, KeyModifiers};
use crossterm::event::Event as CEvent;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use ichnosy::app::Ichnosy;
use ichnosy::error::IchnosyError;
use ichnosy_macfs::fs_error::FSError;
use crate::cli::{Commands, CLI};

mod cli;
mod macros;

fn main() {
    let cli = CLI::parse();

    enable_raw_mode().unwrap();

    match cli.command {
        Some(Commands::Record { path }) => {
            let (tx, rx) = mpsc::channel();

            let mut app = Ichnosy::new(vec![
                path.clone()
            ], rx).unwrap();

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

            match app.watch() {
                Ok(_) => {}
                Err(err) => {
                    if let IchnosyError::MacFSError(FSError::Stopped) = err {
                        app.compile();

                        fs::write(path + "/recording.ichn", app.output().to_string()).unwrap();
                    } else {
                        cross_println!("{:?}", err);
                    }
                }
            };


        }
        None => {
            disable_raw_mode().unwrap();
            cli.print_help().unwrap();
            enable_raw_mode().unwrap();
        }
    }

    disable_raw_mode().unwrap();
    stdout().flush().unwrap();
}
