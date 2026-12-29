use std::error::Error;
use std::fmt;

const LOAN_DAYS: u32 = 14;

#[derive(Debug, PartialEq)]
pub enum BookStatus {
    Available,
    Borrowed { member_id: u32, due_day: u32 },
}

pub struct Book {
    pub id: u32,
    pub title: String,
    pub status: BookStatus,
}

pub struct Member {
    pub id: u32,
    pub name: String,
}

pub struct Library {
    books: Vec<Book>,
    members: Vec<Member>,
}

#[derive(Debug, PartialEq)]
pub enum LoanError {
    NoSuchMember(u32),
    NoSuchBook(u32),
    AlreadyBorrowed { book_id: u32, due_day: u32 },
}

impl fmt::Display for LoanError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoanError::NoSuchMember(id) => write!(f, "there is no member {}", id),
            LoanError::NoSuchBook(id) => write!(f, "there is no book {}", id),
            LoanError::AlreadyBorrowed { book_id, due_day } => {
                write!(f, "book {} is borrowed until day {}", book_id, due_day)
            }
        }
    }
}

impl Error for LoanError {}

impl Library {
    pub fn new() -> Library {
        Library {
            books: Vec::new(),
            members: Vec::new(),
        }
    }

    pub fn add_book(&mut self, id: u32, title: &str) {
        self.books.push(Book {
            id,
            title: title.to_string(),
            status: BookStatus::Available,
        });
    }

    pub fn add_member(&mut self, id: u32, name: &str) {
        self.members.push(Member {
            id,
            name: name.to_string(),
        });
    }

    pub fn borrow_book(
        &mut self,
        book_id: u32,
        member_id: u32,
        today: u32,
    ) -> Result<u32, LoanError> {
        if !self.has_member(member_id) {
            return Err(LoanError::NoSuchMember(member_id));
        }
        for i in 0..self.books.len() {
            if self.books[i].id == book_id {
                if let BookStatus::Borrowed { due_day, .. } = self.books[i].status {
                    return Err(LoanError::AlreadyBorrowed { book_id, due_day });
                }

                let due_day = today + LOAN_DAYS; // how long is a loan?
                self.books[i].status = BookStatus::Borrowed { member_id, due_day };
                return Ok(due_day);
            }
        }
        Err(LoanError::NoSuchBook(book_id)) // we looked at every book, and it isn't here
    }

    pub fn return_book(&mut self, book_id: u32) -> bool {
        for i in 0..self.books.len() {
            if self.books[i].id == book_id {
                if self.books[i].status == BookStatus::Available {
                    return false;
                }
                self.books[i].status = BookStatus::Available;
                return true;
            }
        }
        false
    }

    pub fn is_late(&self, book_id: u32, today: u32) -> bool {
        for book in &self.books {
            if book.id == book_id {
                return match &book.status {
                    BookStatus::Available => false,
                    BookStatus::Borrowed { due_day, .. } => today > *due_day,
                };
            }
        }
        false
    }

    pub fn count_late(&self, today: u32) -> u32 {
        let mut count = 0;
        for book in &self.books {
            if let BookStatus::Borrowed { due_day, .. } = book.status {
                if today > due_day {
                    count += 1;
                }
            }
        }

        count
    }

    pub fn books(&self) -> &[Book] {
        &self.books
    }

    fn has_member(&self, member_id: u32) -> bool {
        for member in &self.members {
            if member.id == member_id {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Library {
        let mut library = Library::new();
        library.add_book(1, "The Rust Book");
        library.add_book(2, "Clean Code");
        library.add_member(10, "Sara");
        library.add_member(11, "Ali");
        library
    }

    #[test]
    fn a_new_book_is_available() {
        let library = sample();
        assert_eq!(library.books()[0].status, BookStatus::Available);
    }

    #[test]
    fn borrowing_gives_the_due_day() {
        let mut library = sample();
        assert_eq!(library.borrow_book(1, 10, 100), Ok(114));
        assert_eq!(
            library.books()[0].status,
            BookStatus::Borrowed {
                member_id: 10,
                due_day: 114,
            }
        );
    }

    #[test]
    fn a_borrowed_book_cannot_be_borrowed_again() {
        let mut library = sample();
        library.borrow_book(1, 10, 100);
        assert_eq!(
            library.borrow_book(1, 11, 101),
            Err(LoanError::AlreadyBorrowed {
                book_id: 1,
                due_day: 114
            })
        );
    }

    #[test]
    fn unknown_book_or_member_is_none() {
        let mut library = sample();
        assert_eq!(
            library.borrow_book(99, 10, 100),
            Err(LoanError::NoSuchBook(99))
        );
        assert_eq!(
            library.borrow_book(1, 99, 100),
            Err(LoanError::NoSuchMember(99))
        );
    }

    #[test]
    fn a_returned_book_is_available_again() {
        let mut library = sample();
        library.borrow_book(1, 10, 100);
        assert!(library.return_book(1));
        assert_eq!(library.borrow_book(1, 11, 120), Ok(134));
    }

    #[test]
    fn returning_a_book_that_is_not_borrowed_is_false() {
        let mut library = sample();
        assert!(!library.return_book(1));
        assert!(!library.return_book(99));
    }

    #[test]
    fn a_book_is_late_after_the_due_day() {
        let mut library = sample();
        library.borrow_book(1, 10, 100);
        assert!(!library.is_late(1, 114));
        assert!(library.is_late(1, 115));
        assert!(!library.is_late(2, 115));
    }

    #[test]
    fn counts_late_books() {
        let mut library = Library::new();
        library.add_book(1, "The Rust Book");
        library.add_book(2, "Clean Code");
        library.add_member(10, "Sara");
        assert_eq!(library.borrow_book(1, 10, 100), Ok(114));
        assert_eq!(library.borrow_book(2, 10, 110), Ok(124));
        assert_eq!(library.count_late(114), 0);
        assert_eq!(library.count_late(120), 1);
        assert_eq!(library.count_late(125), 2);
    }

    #[test]
    fn errors_have_a_readable_text() {
        assert_eq!(LoanError::NoSuchBook(9).to_string(), "there is no book 9");
    }
}
