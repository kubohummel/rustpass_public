use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use std::io::{self, Read};

fn main() {
    // Read password from stdin or use default
    let mut password = String::new();
    
    if io::stdin().read_to_string(&mut password).is_ok() && !password.trim().is_empty() {
        password = password.trim().to_string();
    } else {
        password = "admin".to_string();
    }

    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .expect("Failed to hash password")
        .to_string();

    // Only output the hash for script consumption
    println!("{}", password_hash);
}
