use serde::{Deserialize, Serialize};
use std::fs;
mod input;

#[derive(Serialize, Deserialize)]
pub struct Contact {
    pub name: String,
    pub phone: String,
}

pub fn load_contacts() -> Vec<Contact> {
    let json = match fs::read_to_string("contacts.json") {
        Ok(content) => content,
        Err(_) => return Vec::new(),
    };

    serde_json::from_str(&json).expect("Error convirtiendo JSON")
}

pub fn save_contacts(contacts: &Vec<Contact>) {
    let json = serde_json::to_string_pretty(contacts).expect("Error convirtiendo contactos a JSON");

    fs::write("contacts.json", json).expect("Error guardando contactos");
}

fn add_contact(list: &mut Vec<Contact>) {
    loop {
        println!();
        println!("Nombre:");
        let contact = read_input();
        if list.iter().any(|c| c == &contact) {
            println!("Ese contacto ya existe.");
        } else if contact == "" {
            println!("No puedes agregar un contacto vacío")
        } else {
            list.push(contact);
            println!("Contacto agregado.");
            print_menu();
            break;
        }
    }
}
