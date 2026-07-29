mod contact;
mod input;

fn main() {
    print_interactive_menu();
}

fn interactive_menu() {
    let option = input::read_input();
}

fn print_interactive_menu() {
    println!();
    println!("=== CONTACTOS ===");
    println!();
    println!("1. Add contact");
    println!("2. Edit contact");
    println!("3. List contact");
    println!("4. Search contact");
    println!("5. Delete contact");
}
