use std::io::{self, Write};
use std::collections::HashMap;

use crate::clear_console;
use crate::commands::{Command, WebCommand};

pub struct Application {
    commands: HashMap<String, Box<dyn Command>>,
}

impl Application {
    pub fn new() -> Self {
        let mut commands_map: HashMap<String, Box<dyn Command>> = HashMap::new();
        commands_map.insert("open_web".to_string(), Box::new(WebCommand));

        Application {
            commands: commands_map,
        }
    }

    pub fn run(&mut self) {
        println!("Добро пожаловать в Rust Assistant!");
        println!("Я могу понимать простые команды.");
        println!("Попробуйте сказать: 'открой браузер'.");

        loop {
            print!("Скажите что-нибудь (или введите 'exit'): ");
            io::stdout().flush().expect("Не удалось очистить буфер вывода.");

            let mut input = String::new();
            io::stdin().read_line(&mut input)
                .expect("Не удалось прочитать строку");

            let trimmed_input = input.trim().to_lowercase();

            if trimmed_input == "exit" {
                println!("Выход из приложения. До свидания!");
                break;
            }

            let (intent, args) = self.understand_command(&trimmed_input);

            match intent {
                Some(intent_name) => {
                    self.execute_command(&intent_name, &args);
                },
                None => {
                    println!("Извините, я не понял команду: '{}'.", trimmed_input);
                }
            }
        }
    }

    fn understand_command(&self, text_input: &str) -> (Option<String>, String) {
        clear_console!();
        if text_input.contains("браузер") || text_input.contains("web") || text_input.contains("веб") || text_input.contains("открой") {
            let url = if text_input.contains("google") {
                "https://www.google.com"
            } else if text_input.contains("youtube") {
                "https://www.youtube.com"
            } else {
                ""
            };
            (Some("open_web".to_string()), url.to_string())
        } else {
            (None, String::new())
        }
    }

    fn execute_command(&self, intent_name: &str, args: &str) {
        if let Some(command) = self.commands.get(intent_name) {
            match command.execute(args) {
                Ok(_) => {},
                Err(e) => eprintln!("Ошибка при выполнении команды '{}': {}", intent_name, e),
            }
        } else {
            eprintln!("Внутренняя ошибка: неизвестное намерение '{}'.", intent_name);
        }
    }
}