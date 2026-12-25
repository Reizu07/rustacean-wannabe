#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Genre {
    Programming,
    Fiction,
}

pub struct Book {
    pub title: String,
    genre: Genre,
}

impl Book {
    pub fn new(title: &str, genre: Genre) -> Self {
        Self {
            title: super::trim_title(title),
            genre,
        }
    }

    pub fn genre(&self) -> Genre {
        self.genre
    }
}
