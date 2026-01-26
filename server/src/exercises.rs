use std::collections::HashMap;
mod models;
mod utils;

use models::User;
use utils::is_valid_username;
// === TÂCHE 1.1 : Fonctions et types ===

fn double(n: i32) -> i32 {
    n * 2
}

fn is_adult(age: u8) -> bool {
    age >= 18
}

fn greet(name: String) -> String {
    format!("Hello, {}!", name)
}

// === TÂCHE 1.2 : Mutabilité ===

fn increment_all(mut numbers: Vec<i32>) -> Vec<i32> {
    for i in 0..numbers.len() {
        numbers[i] += 1;
    }
    numbers
}

// === TÂCHE 2.1 : String vs &str ===

fn get_first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(index) => &text[..index],
        None => text,
    }
}

fn make_uppercase(text: &str) -> String {
    text.to_uppercase()
}

fn count_chars(text: &str) -> usize {
    text.chars().count()
}

// === TÂCHE 2.2 : Références mutables ===

fn append_suffix(text: &mut String, suffix: &str) {
    text.push_str(suffix);
}

// === TÂCHE 2.3 : Vec avec références ===

fn find_by_prefix<'a>(words: &'a Vec<String>, prefix: &str) -> Option<&'a String> {
    for word in words {
        if word.starts_with(prefix) {
            return Some(word);
        }
    }
    None
}

fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

// === TÂCHE 3.1 : Option ===

fn find_max(numbers: Vec<i32>) -> Option<i32> {
    if numbers.is_empty() {
        return None;
    }
    let mut max = numbers[0];
    for n in numbers {
        if n > max {
            max = n;
        }
    }
    Some(max)
}

fn get_at_index(vec: Vec<String>, index: usize) -> Option<String> {
    if index < vec.len() {
        Some(vec[index].clone())
    } else {
        None
    }
}

// === TÂCHE 3.2 : Result ===

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

fn parse_age(input: &str) -> Result<u8, String> {
    match input.parse::<u8>() {
        Ok(age) => {
            if age > 120 {
                Err(String::from("Age too high (max 120)"))
            } else {
                Ok(age)
            }
        }
        Err(_) => Err(String::from("Invalid number")),
    }
}

// === TÂCHE 3.3 : Chaînage avec ? ===

fn parse_and_double(input: &str) -> Result<i32, String> {
    let number: i32 = input
        .parse()
        .map_err(|_| String::from("Failed to parse number"))?;
    Ok(number * 2)
}

// === TÂCHE 4.1 : Struct ===

struct Person {
    name: String,
    age: u8,
    email: String,
}

impl Person {
    fn new(name: String, age: u8, email: String) -> Self {
        Person { name, age, email }
    }

    fn is_adult(&self) -> bool {
        self.age >= 18
    }

    fn display(&self) -> String {
        format!("{} ({}) - {}", self.name, self.age, self.email)
    }
}

// === TÂCHE 4.2 : HashMap ===

fn add_contact(map: &mut HashMap<String, String>, name: String, phone: String) {
    map.insert(name, phone);
}

fn remove_contact(map: &mut HashMap<String, String>, name: &str) -> bool {
    map.remove(name).is_some()
}
// === MAIN ===

fn main() {
    // Tests 1.1
    println!("double(5) = {}", double(5));
    println!("double(-3) = {}", double(-3));
    println!("is_adult(17) = {}", is_adult(17));
    println!("is_adult(18) = {}", is_adult(18));
    println!("{}", greet(String::from("Lucas")));
    
    // Tests 1.2
    let nums = vec![1, 2, 3, 4, 5];
    println!("increment_all({:?}) = {:?}", vec![1,2,3,4,5], increment_all(nums));
    
    // Tests 2.1
    let phrase = "Hello World Rust";
    println!("get_first_word(\"{}\") = \"{}\"", phrase, get_first_word(phrase));
    println!("make_uppercase(\"{}\") = \"{}\"", phrase, make_uppercase(phrase));
    println!("count_chars(\"{}\") = {}", phrase, count_chars(phrase));
    // Tests 2.2
    let mut message = String::from("Hello");
    append_suffix(&mut message, " World!");
    println!("append_suffix result: {}", message);
    // Tests 2.3
    let words = vec![
        String::from("apple"),
        String::from("banana"),
        String::from("cherry"),
    ];
    println!("find_by_prefix with 'ba': {:?}", find_by_prefix(&words, "ba"));
    println!("find_by_prefix with 'xyz': {:?}", find_by_prefix(&words, "xyz"));
    println!("total_length: {}", total_length(&words));

    // Tests 3.1
    println!("find_max([3,1,4,1,5]) = {:?}", find_max(vec![3, 1, 4, 1, 5]));
    println!("find_max([]) = {:?}", find_max(vec![]));
    
    let fruits = vec![String::from("apple"), String::from("banana")];
    println!("get_at_index(fruits, 0) = {:?}", get_at_index(fruits.clone(), 0));
    println!("get_at_index(fruits, 5) = {:?}", get_at_index(fruits, 5));

    // Tests 3.2
    println!("divide(10, 2) = {:?}", divide(10.0, 2.0));
    println!("divide(10, 0) = {:?}", divide(10.0, 0.0));
    println!("parse_age(\"25\") = {:?}", parse_age("25"));
    println!("parse_age(\"150\") = {:?}", parse_age("150"));
    println!("parse_age(\"abc\") = {:?}", parse_age("abc"));
    // Tests 3.3
    println!("parse_and_double(\"21\") = {:?}", parse_and_double("21"));
    println!("parse_and_double(\"abc\") = {:?}", parse_and_double("abc"));

    // Tests 4.1
    let person = Person::new(
        String::from("Lucas"),
        22,
        String::from("lucas@epitech.eu"),
    );
    println!("Person: {}", person.display());
    println!("Is adult: {}", person.is_adult());
    
    let child = Person::new(String::from("Tom"), 10, String::from("tom@email.com"));
    println!("Child: {}", child.display());
    println!("Is adult: {}", child.is_adult());

// Tests 4.2
    let mut contacts: HashMap<String, String> = HashMap::new();
    add_contact(&mut contacts, String::from("Alice"), String::from("0612345678"));
    add_contact(&mut contacts, String::from("Bob"), String::from("0698765432"));
    println!("Contacts: {:?}", contacts);
    
    let removed = remove_contact(&mut contacts, "Alice");
    println!("Removed Alice: {}", removed);
    println!("Contacts after removal: {:?}", contacts);
    
    let not_found = remove_contact(&mut contacts, "Charlie");
    println!("Removed Charlie: {}", not_found);

// Tests 5.1 - Modules
    let user = User::new(1, String::from("Lucas"));
    println!("User: {:?}", user);
    
    println!("is_valid_username(\"Lu\") = {}", is_valid_username("Lu"));
    println!("is_valid_username(\"Lucas\") = {}", is_valid_username("Lucas"));

    
}