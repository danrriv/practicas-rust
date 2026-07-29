use crate::contact::Contact;

mod contact;
mod input;

fn main() {
    print_interactive_menu();
}

fn interactive_menu(contacts: &mut Vec<Contact>) {
    loop {
        let option;
        option = input::read_input();

        match option.trim().parse::<u32>() {
            Ok(option) => match option {
                1 => add_contact(contacts),
                2 => list_contact(contacts),
                3 => break,
                _ => println!("¡Debes elegir una opción válida!"),
            },

            Err(_) => println!("Debes ingresar un número."),
        }
    }
}

fn print_interactive_menu() {
    println!();
    println!("=== CONTACTOS ===");
    println!();
    println!("1. Agregar contacto");
    println!("2. Editar contacto");
    println!("3. Listar contactos");
    println!("4. Buscar contactos");
    println!("5. Eliminar contacto");
    println!("6. Salir");
}
