// #![allow(dead_code)]

// enum Priority {
//     Low,
//     Medium,
//     High,
// }

// enum Status {
//     Todo,
//     Done,
// }

// struct Task {
//     id: u32,
//     title: String,
//     priority: Priority,
//     status: Status,
// }
use std::fs;

fn main() {
    fs::write("note.txt", "Hello file!").expect("could not write");
    let text = fs::read_to_string("note.txt").expect("could not read");
    println!("{}", text);
}
// fn main() {
//     println!("u32               {}", size_of::<u32>());
//     println!("String            {}", size_of::<String>());
//     println!("Vec<Task>         {}", size_of::<Vec<Task>>());
//     println!("Priority          {}", size_of::<Priority>());
//     println!("Task              {}", size_of::<Task>());
//     println!("Option<u32>       {}", size_of::<Option<u32>>());
//     println!("Box<u32>          {}", size_of::<Box<u32>>());
//     println!("Option<Box<u32>>  {}", size_of::<Option<Box<u32>>>());
//     println!("Option<String>    {}", size_of::<Option<String>>());
//     println!("Option<Priority>  {}", size_of::<Option<Priority>>());

//     let long = String::from("A very long title about learning Rust");
//     println!(
//         "stack: {} bytes, heap: {} bytes",
//         size_of_val(&long),
//         long.capacity()
//     );
//     println!("before the move: text at {:p}", long.as_ptr());
//     let moved = long;
//     println!("after the move:  text at {:p}", moved.as_ptr());
// }
