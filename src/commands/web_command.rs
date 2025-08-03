use webbrowser;
use super::Command;

pub struct WebCommand;

impl Command for WebCommand {
    fn execute(&self, args: &str) -> Result<(), String> {
        let url = if args.is_empty() {
            "https://www.google.com"
        } else { args };
        println!("Открываю браузер с URL: {}", url);
        match webbrowser::open(url) {
            Ok(_) => Ok(()),
            Err(e) => Err(format!("Не удалось открыть браузер: {}", e)),
        }
    }
}