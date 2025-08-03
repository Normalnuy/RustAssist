pub trait Command {
    fn execute(&self, args: &str) -> Result<(), String>;
}

pub mod web_command;

pub use web_command::WebCommand;


#[macro_export]
macro_rules! clear_console {
    () => {
        if cfg!(target_os = "windows") {
            let _ = std::process::Command::new("cmd")
                .arg("/c")
                .arg("cls")
                .status();
        } else {
            let _ = std::process::Command::new("clear").status();
        }
    };
}