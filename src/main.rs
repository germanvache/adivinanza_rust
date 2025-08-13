use std::io;
use rand::*;
use std::cmp::*;
use colored::*;

fn main() {
    println!("Adivina el numero!");

    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("El numero secreto es: {secret_number}");
loop {
    println!("Por favor ingresa un numero:");
    let mut guess = String::new();

    io::stdin().read_line( &mut guess)
        .expect("Error al leer la entrada");

    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Por favor ingresa un numero valido");
            continue;
        }
    };

    println!("Tu numero es: {}",guess);

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("{}","El numero es menor que el secreto".red()),
        Ordering::Greater => println!("{}","El numero es mayor que el secreto".red()),
        Ordering::Equal => {
            println!("{}","Felicidades, adivinaste el numero secreto!".green());
            break;
        },
    }
 }

}




