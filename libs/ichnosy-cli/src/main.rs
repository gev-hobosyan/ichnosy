use std::io::{stdout, Write};
use std::sync::mpsc;
use std::{fs, thread};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use clap::Parser;
use crossterm::{event, queue};
use crossterm::cursor::MoveToColumn;
use crossterm::event::{KeyCode, KeyEventKind, KeyModifiers};
use crossterm::event::Event as CEvent;
use crossterm::style::{Color, Print, ResetColor, SetForegroundColor};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType};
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
            let path_buf = PathBuf::from(&path);
            if !path_buf.is_dir() {
                return;
            }

            let ignore_list = check_ignore_list(path_buf);

            let (tx, rx) = mpsc::channel();

            let mut app = Ichnosy::new(vec![
                path.clone()
            ], rx, ignore_list, "dev-0.1", "Test", "ichnosy-cli/dev-0.1").unwrap();

            thread::spawn(move || {
                let dots = ["○", "◉"];
                let mut out = stdout();
                let start = Instant::now();

                loop {
                    let dot_id = ((start.elapsed().as_millis() / 300) % 2) as usize;
                    let dot = dots[dot_id];

                    queue!(
                        out,
                        MoveToColumn(0),
                        SetForegroundColor(Color::Red),
                        Print(dot),
                        Print(" Recording (Press Ctrl-C to stop)"),
                        ResetColor,
                        Clear(ClearType::UntilNewLine),
                    ).unwrap();
                    out.flush().unwrap();

                    if event::poll(Duration::from_millis(100)).unwrap() {
                        if let CEvent::Key(key) = event::read().unwrap() {
                            if key.kind == KeyEventKind::Press {
                                match (key.code, key.modifiers) {
                                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => {
                                        tx.send(false).unwrap();
                                        cross_println!("");
                                        break;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            });

            // "·", "•", "●"

            match app.watch() {
                Ok(_) => {}
                Err(err) => {
                    if let IchnosyError::MacFSError(FSError::Stopped) = err {
                        app.compile();

                        fs::write(path + "/recording.ichn", app.output().to_string()).unwrap();
                    } else {
                        cross_println!("{}", err);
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

fn check_ignore_list(path: PathBuf) -> Vec<String> {
    for entry in path.read_dir().unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() == ".ichn-ignore" {
            let contents = fs::read_to_string(entry.path()).unwrap();
            let ignore_list: Vec<String> = contents.split("\n")
                .filter(|line| !line.is_empty())
                .map(|line| {
                    line.to_string()
                }).collect();

            return ignore_list;
        }
    }

    vec![]
}