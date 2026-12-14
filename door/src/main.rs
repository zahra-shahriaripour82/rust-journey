use std::io;

#[derive(Debug, PartialEq)]
enum Door {
    Open,
    Closed,
    Locked,
}

#[derive(Debug, PartialEq)]
enum Action {
    Open,
    Close,
    Lock,
    Unlock,
}

fn parse_action(text: &str) -> Option<Action> {
    match text {
        "open" => Some(Action::Open),
        "close" => Some(Action::Close),
        "lock" => Some(Action::Lock),
        "unlock" => Some(Action::Unlock),
        _ => None,
    }
}

fn ask(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

impl Door {
    fn apply(&self, action: &Action) -> Option<Door> {
        match (self, action) {
            (Door::Closed, Action::Open) => Some(Door::Open),
            (Door::Open, Action::Close) => Some(Door::Closed),
            (Door::Closed, Action::Lock) => Some(Door::Locked),
            (Door::Locked, Action::Unlock) => Some(Door::Closed),
            _ => None,
        }
    }
}

fn main() {
    let mut door = Door::Closed;
    println!(
        "The door is {:?}. Commands: open, close, lock, unlock, quit",
        door
    );
    loop {
        let line = ask(">");
        if line == "quit" {
            break;
        }
        let Some(action) = parse_action(&line) else {
            println!("Unknown command: '{}'", line);
            continue;
        };
        if let Some(new_door) = door.apply(&action) {
            door = new_door;
            println!("The door is now {:?}", door);
        } else {
            println!("You can't {} a door that is {:?}!", line, door);
        }
    }

    println!("Bye! The door stays {:?}", door);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_actions() {
        assert_eq!(parse_action("open"), Some(Action::Open));
        assert_eq!(parse_action("unlock"), Some(Action::Unlock));
    }

    #[test]
    fn closed_door_can_open_and_lock() {
        assert_eq!(Door::Closed.apply(&Action::Open), Some(Door::Open));
        assert_eq!(Door::Closed.apply(&Action::Lock), Some(Door::Locked));
    }

    #[test]
    fn unknown_action_is_none() {
        assert_eq!(parse_action("kick"), None);
    }

    #[test]
    fn open_door_cannot_be_locked() {
        assert_eq!(Door::Open.apply(&Action::Lock), None);
    }

    #[test]
    fn locked_door_cannot_open() {
        assert_eq!(Door::Locked.apply(&Action::Open), None);
        assert_eq!(Door::Locked.apply(&Action::Unlock), Some(Door::Closed));
    }
}
