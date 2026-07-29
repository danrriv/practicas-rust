use std::env;

pub fn cli() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Debes indicar una acción");
        return;
    }

    let command = &args[1];

    match command.as_str() {
        "add" => {
            println!("Hola");
        }
        "edit" => {
            println!("Adiós");
        }
        "search" => {
            println!("Adiós");
        }
        "list" => {
            println!("Adiós");
        }
        "delete" => {
            println!("Adiós");
        }
        _ => {
            println!("Comando desconocido");
        }
    }
}
