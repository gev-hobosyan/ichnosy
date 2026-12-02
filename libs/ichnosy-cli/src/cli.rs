use clap::Parser;
use colored::Colorize;
use figlet_rs::FIGlet;

#[derive(Debug, Parser)]
#[command(name = "ichnosy")]
#[command(version = "beta-0.1")]
#[command(disable_version_flag = true)]
#[command(disable_help_flag = true)]
pub struct CLI {

}

impl CLI {
    pub(crate) fn print_help(&self) -> Result<(), String> {
        let font = FIGlet::from_content(include_str!("../fonts/shadow.flf"))?;
        let logo = font.convert("Ichnosy CLI");

        if let Some(logo) = logo {
            println!("{}", logo.to_string().truecolor(35, 134, 137))
        }

        Ok(())
    }
}