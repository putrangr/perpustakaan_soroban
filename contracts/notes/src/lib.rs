#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Env, String, Symbol, Vec, Address};

// Struktur data buku
#[contracttype]
#[derive(Clone, Debug)]
pub struct Book {
    id: u64,
    title: String,
    author: String,
    is_borrowed: bool,
    borrower: Option<Address>,
}

// Storage key
const BOOK_DATA: Symbol = symbol_short!("BOOK_DATA");

#[contract]
pub struct LibraryContract;

#[contractimpl]
impl LibraryContract {

    // Ambil semua buku
    pub fn get_books(env: Env) -> Vec<Book> {
        env.storage().instance().get(&BOOK_DATA).unwrap_or(Vec::new(&env))
    }

    // Tambah buku baru
    pub fn add_book(env: Env, title: String, author: String) -> String {
        let mut books: Vec<Book> = env.storage().instance().get(&BOOK_DATA).unwrap_or(Vec::new(&env));

        let book = Book {
            id: env.prng().gen::<u64>(),
            title,
            author,
            is_borrowed: false,
            borrower: None,
        };

        books.push_back(book);
        env.storage().instance().set(&BOOK_DATA, &books);

        String::from_str(&env, "Buku berhasil ditambahkan")
    }

    // Pinjam buku
    pub fn borrow_book(env: Env, id: u64, user: Address) -> String {
        let mut books: Vec<Book> = env.storage().instance().get(&BOOK_DATA).unwrap_or(Vec::new(&env));

        for i in 0..books.len() {
            let mut book = books.get(i).unwrap();

            if book.id == id {
                if book.is_borrowed {
                    return String::from_str(&env, "Buku sedang dipinjam");
                }

                book.is_borrowed = true;
                book.borrower = Some(user);

                books.set(i, book);
                env.storage().instance().set(&BOOK_DATA, &books);

                return String::from_str(&env, "Berhasil meminjam buku");
            }
        }

        String::from_str(&env, "Buku tidak ditemukan")
    }

    // Kembalikan buku
    pub fn return_book(env: Env, id: u64) -> String {
        let mut books: Vec<Book> = env.storage().instance().get(&BOOK_DATA).unwrap_or(Vec::new(&env));

        for i in 0..books.len() {
            let mut book = books.get(i).unwrap();

            if book.id == id {
                if !book.is_borrowed {
                    return String::from_str(&env, "Buku belum dipinjam");
                }

                book.is_borrowed = false;
                book.borrower = None;

                books.set(i, book);
                env.storage().instance().set(&BOOK_DATA, &books);

                return String::from_str(&env, "Buku berhasil dikembalikan");
            }
        }

        String::from_str(&env, "Buku tidak ditemukan")
    }

    // Hapus buku
    pub fn delete_book(env: Env, id: u64) -> String {
        let mut books: Vec<Book> = env.storage().instance().get(&BOOK_DATA).unwrap_or(Vec::new(&env));

        for i in 0..books.len() {
            if books.get(i).unwrap().id == id {
                books.remove(i);
                env.storage().instance().set(&BOOK_DATA, &books);

                return String::from_str(&env, "Buku berhasil dihapus");
            }
        }

        String::from_str(&env, "Buku tidak ditemukan")
    }
}

mod test;