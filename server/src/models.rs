#[derive(Debug, Clone)]
pub struct User {
    pub id: u32,
    pub username: String,
}

impl User {
    pub fn new(id: u32, username: String) -> Self {
        User { id, username }
    }
}
