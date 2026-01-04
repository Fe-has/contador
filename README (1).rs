scr/main.rs
use std::env;
use std::thread;
use std::time::Duration;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Uso: contador <número>");
        println!("Conta de 1 até o número informado com intervalo de 200ms entre cada número.");
        return;
    }

    let num_str = &args[1];
    let num: u32 = match num_str.parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Erro: '{}' não é um número válido.", num_str);
            return;
        }
    };

    for i in 1..=num {
        println!("{}", i);
        thread::sleep(Duration::from_millis(200));
    }
}