//! Utilities
//! Responsable: Lucas

use rand::Rng;

/// Génère un code d'invitation aléatoire de 8 caractères alphanumériques.
/// Exemple : "Xk9mBz3Q"
pub fn generate_invite_code() -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    (0..8)
        .map(|_| CHARSET[rng.gen_range(0..CHARSET.len())] as char)
        .collect()
}

/// Vérifie qu'un username est valide (3-20 caractères)
pub fn is_valid_username(username: &str) -> bool {
    username.len() >= 3 && username.len() <= 20
}
