impl Book {
    fn new(title: &str, author: &str, pages: u32) -> Book {
        Book {
            title: title.to_string(),
            author: author.to_string(),
            pages,
            read: false,
        }
    }

    fn is_long(&self) -> bool {
        self.pages > 300
    }

    fn mark_read(&mut self) {
        self.read = true;
    }

    fn summary(&self) -> String {
        let mark = if self.read { "✓" } else { " " };
        format!(
            "[{}] {} by {} ({} pages)",
            mark, self.title, self.author, self.pages
        )
    }
}

impl Library {
    fn new() -> Library {
        Library { books: Vec::new() }
    }

    fn add(&mut self, book: Book) {
        self.books.push(book);
    }

    fn count_unread(&self) -> usize {
        let mut count = 0;
        for book in &self.books {
            if !book.read {
                count += 1;
            }
        }
        count
    }

    fn print_all(&self) {
        for book in &self.books {
            println!("{}", book.summary());
        }
    }
}

fn main() {
    let mut rust_book = Book::new("The Rust Book", "Klabnik & Nichols", 560);
    println!("{:?}", rust_book);
    println!("long? {}", rust_book.is_long());
    rust_book.mark_read();
    println!("{:#?}", rust_book);

    let mut library = Library::new();
    library.add(rust_book);
    library.add(Book::new("The Little Prince", "Saint-Exupéry", 96));
    library.add(Book::new("Dune", "Frank Herbert", 412));

    library.print_all();
    println!("unread: {}", library.count_unread());
}
