// 1. Declara a pasta 'mods' como um módulo
mod modules; 

// 2. Atalhos para não digitar o caminho todo
use modules::models::User;
use modules::utils;

fn main() {
    let usuario = User {
        username: String::from("Wagner"),
    };

    utils::saudar(&usuario.username);
    println!("Usuário: {:?}", usuario);
}