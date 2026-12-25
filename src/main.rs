// use std::fs::File;
// use std::io::ErrorKind;
// use std::fs;
// use std::io;
// use std::io::{self, Read};
// use std::fmt::Display;
// use std::thread;


fn main() {

    // iterators
    let v1 =vec![1, 2, 3];

    let mut v1_iter = v1.iter();

    println!("{}", v1_iter.next().unwrap()); // some(&1)
    println!("{}", v1_iter.next().unwrap()); // some(&2)
    println!("{}", v1_iter.next().unwrap()); // some(&3)
    println!("{}", v1_iter.next().unwrap()); // None


    //closures

    //  #[derive(Debug)]
    // struct Rectangle {
    //     width: u32,
    //     height: u32,
    // }

    // let mut list =  [
    //     Rectangle { width: 2, height: 5 },
    //     Rectangle { width: 6, height: 4 },
    //     Rectangle { width: 9, height: 1 },
    //     Rectangle { width: 5, height: 7 },
    // ];

    // let mut sort_operations = vec![];
    // let value = String::from("closure called");


    // list.sort_by_key(|r| { 
    //     sort_operations.push(value); //fails cause sort_by_key impliments FnMut which is called for each element of list. once the value has been moved here(remember closures automatically determine whether to borrow mutate or take ownership) the first time it cant be moved again for the rest of the elements ccausing an error on the second call. of course taking a reference intead with &value would work
    //     r.width
    // });

    // println!("sorted by width: {sort_operations:#?}");

    
    // #[derive(Debug)]
    // struct Rectangle {
    //     width: u32,
    //     height: u32,
    // }

    // let mut list =  [
    //     Rectangle { width: 2, height: 5 },
    //     Rectangle { width: 6, height: 4 },
    //     Rectangle { width: 9, height: 1 },
    //     Rectangle { width: 5, height: 7 },
    // ];

    // list.sort_by_key(|r| r.width);
    // println!("sorted by width: {list:#?}")



    // let list = vec![1, 2, 3];
    // println!("before thread: {list:?}");

    // thread::spawn(move || println!("from thread(taking ownership) {list:?}"))
    //     .join()// for control to ensure main thread waits for this child thread to finish executing
    //     .unwrap();

    
    
    
    // let mut list = vec![1, 2, 3];
    // println!("before closure: {list:?}");

    // let mut borrows_mutably = || list.push(7);

    // //println!("after declairing closure: {list:?}");
    // borrows_mutably();
    // println!("after calling closure: {list:?}");

    // let list = vec![1, 2, 3];
    // println!("before closure: {list:?}");

    // let borrows_imutably = || println!("closure borrow: {list:?}");

    // println!("after declairing closure: {list:?}");
    // borrows_imutably();
    // println!("after calling closure: {list:?}");




    // let add_1 = |x: i32| -> i32 { x+1};
    // let add_2 = |x| {x+1};
    // let add_3 = |x| x+1;

    // let v = add_1(-1);
    // let x = add_1(0);
    // let y = add_2(1);
    // let z = add_3(2);


    // println!("add_1(-1): {}", v);
    // println!("add_1(0): {}", x);
    // println!("add_2: {}", y);
    // println!("add_3: {}", z);



    // //generic types in struct definitions

    // //different types
    // #[derive(Debug)]
    // struct Point2<T, U> {
    //     x: T,
    //     y: U,
    // }

    // impl<T: Display, U: Display> Point2<T, U> {
    //     fn concatenate(&self) -> String {
    //         format!("{} {}", self.x, self.y)
    //     }
    // }

    // let number2 = Point2 {
    //     x: 78,
    //     y: "boom".to_string(),
    // };

    // println!("number: {number2:#?}");
    // println!("x: {0}", number2.x);
    // println!("x: {}", number2.y);

    // let combined = number2.concatenate();

    // println!("combined: {}", combined)

    // // same type
    // #[derive(Debug)]
    // struct Point<T> {
    //     x: T,
    //     y: T,
    // }

    // let number = Point { x: 78, y: 6 };

    // println!("number: {number:#?}");
    // println!("x: {0}", number.x);
    // println!("x: {}", number.y);

    // // code deduplication using generic types
    // fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    //     let mut largest = &list[0];

    //     for item in list {
    //         if item > largest {
    //             largest = item;
    //         }
    //     }

    //     largest
    // }

    // let ints = vec![1, 3, 7, 9];
    // let largest_int = largest(&ints);
    // println!("the largest char: {largest_int}");

    // let chars = vec!['k', 'j', 'g'];
    // let largest_char = largest(&chars);
    // println!("the largest char: {largest_char}");

    // // error propagation

    // fn last_char_of_first_line(text: &str) -> Option<char> {
    //     text.lines().next()?.chars().last()
    // }

    // let last_char = last_char_of_first_line("boo\nm")?;

    // println!("last char: {last_char}");

    // //even shorter still
    // fn read_username_from_file() -> Result<String, io::Error> {
    //     fs::read_to_string("hello.txt")
    // }

    // //even shorter
    // fn read_username_from_file() -> Result<String, io::Error> {
    //     let mut username = String::new();

    //     File::open("hello.txt")?.read_to_string(&mut username)?;

    //     Ok(username)
    // }

    // // shorthand
    // fn read_username_from_file() -> Result<String, io::Error> {
    //     let mut username_file = File::open("hello.txt")?;

    //     let mut username = String::new();

    //     username_file.read_to_string(&mut username)?;
    //     Ok(username)
    // }

    // // long form with match
    // fn read_username_from_file() -> Result<String, io::Error> {
    //     let username_file_result = File::open("hello.txt");

    //     let mut username_file = match username_file_result {
    //         Ok(file) => file,
    //         Err(e) => return Err(e),
    //     };

    //     let mut username = String::new();

    //     match username_file.read_to_string(&mut username) {
    //         Ok(_) => Ok(username),
    //         Err(e) => Err(e),
    //     }
    // }

    // let username = read_username_from_file().unwrap();

    // println!("username: {username}");

    // panic!("crash and burn!");

    // propagating errors

    // //error handling using expect
    // let greeting_file = File::open("hello.txt")
    //     .expect("hello.txt should be included in this project")

    // //error handling using unwrap
    // let greeting_file = File::open("hello.txt").unwrap();

    // error handling using closures(prefered)
    // let greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
    //     if error.kind() == ErrorKind::NotFound {
    //         File::create("hello.txt").unwrap_or_else(|error| {
    //             panic!("Problem creating file: {error}")
    //         })
    //     } else {
    //         panic!("Problem opening file");
    //     }
    // });

    // // error handling using match(bulkier)
    // match greeting_file {
    //     Ok(file) => file,
    //     Err(error) => match error.kind() {
    //         ErrorKind::NotFound => match File::create("hello.txt") {
    //             Ok(fc) => fc,
    //             Err(e) => panic!("Problem creating file: {e:#?}"),
    //         },

    //         _ => {
    //             panic!("problem opening file.Error: {error}")
    //         }
    //     },
    // };

    // #[derive(Debug)]
    // struct User {
    //     username: String,
    //     is_active: bool,
    //     area: u32,
    //     email: String,
    //     sign_in_count: u64,
    // }

    // let mut user1 = User {
    //     username: String::from("eustus"),
    //     is_active: true,
    //     email: String::from("eustus@mail.com"),
    //     sign_in_count: 33,
    //     area: 70,
    // };

    // fn build_user(email: String, username: String) -> User {
    //     User {
    //         username: username,
    //         email: email,
    //         is_active: true,
    //         sign_in_count: 1,
    //     }
    // }

    // short hand
    // fn build_user(email: String, username: String) -> User {
    //     User {
    //         username,
    //         email,
    //         is_active: true,
    //         sign_in_count: 1,
    //         area: 60,
    //     }
    // }

    //let user2 = build_user(String::from("boom@cha.com"), String::from("boom"));

    // // struct update syntax
    // let user3 = User {
    //     email: String::from("email@example.com"),
    //     area: dbg!(30 * 2),
    //     ..user1
    // };

    // dbg!(&user3); //we use a reference cause dbg! takes ownership

    //println!("old mail: {}", user1.email);
    //user1.email = String::from("boom@example.com");
    //println!("current mail: {user3:#?}");
    //println!("current mail: {}", user1.username); //causes an error because using update syntax moves the fields you didnt specify values for from user1 to user3 making them unusable after creating user3.

    // let s = "hello world".to_string();

    // //string slices
    // let first = &s[0..4];
    // //let secnd = &s[6..11];

    // println!("{}", first);

    // let mut s = String::from("hel lo");

    // let word = first(&s);

    // fn first(s: &str) -> &str {
    //     let bytes = s.as_bytes();

    //     for (i, &item) in bytes.iter().enumerate() {
    //         if item == b' ' {
    //             return &s[..i];
    //         }
    //     }

    //     &s
    // }

    // s.clear();
    // println!("{}", word);

    // let mut r = "hello".to_string();

    // {
    //     //scope here allows us to have a second mutable reference. a mutable refence is ussualy illegal when theres more than one reference
    //     let s = &mut r;
    // }

    // let mut y = &mut r;

    // change(&mut y);

    // println!("{}", y);

    // fn change(some_string: &mut String) {
    //     some_string.push_str(", world");
    // }

    //closures (basically shorthand functions used to reduce cluttering)

    // let y = 4;
    // let triple = |x: i32| -> i32 { x * y };

    // println!("{}", triple(3));

    // ownership with regard to functions(same as with variable)
    // fn s() {
    //     let s = String::from("helooo"); //s now in scope

    //     print_it(s); //function takes ownership pf s taking it out of scope in this function
    // s is out of scope
    //     let x = s; //s is already out of scope.
    //     println!("{}", x); //this ends in an error
    // }

    // fn print_it(some_string: String) {
    //     println!("{}", some_string) //this will print
    // }

    // string literal
    // let x = "hello";
    // let mut y: String = x.to_string(); //String::from(format!("{:0>3}", &x));
    // y.push_str(", world");

    //let z = y; //perform a shallow copy
    //let z = y.clone(); //perform a deep copy instead. deep copies(heap stored data such as String type) tend to make code memory inefficient
    //string literals(&str) are stored in the stack so the above does not apply

    // println!("{}", y);
    // println!("{}", z);

    //formatting
    // //1. type
    // println!("type");
    // let a = String::from(format!("hexadecimal lowercase: {:x}", 255));
    // let b = String::from(format!("hexadecimal uppercase: {:X}", 255));
    // let c = String::from(format!("binary: {:b}", 255));
    // let d = String::from(format!("octal: {:o}", 255));
    // let e = String::from(format!("debug mode: {:?}", 255));
    // let f = String::from(format!("normal: {}", 255));

    // println!("{f}\n{a}\n{b}\n{c}\n{d}\n{e}");
    // println!("\n{:x}\n\n", 255);

    // //2. width (min no of columns)
    // println!("width");
    // println!("{:5}", 56);
    // println!("{:5}", "boom"); //width is inclusive of whatever is being output
    // println!("\n\n");

    // //3. align
    // println!("align");
    // println!("{:5<}", 400); //left aligned
    // println!("{:>5}", 400); //right aligned
    // println!("{:^5}", 400); //centered
    // println!("\n\n");

    // //4. fill(what character to pad with)
    // println!("fill");
    // println!("{:*>5}", 444); //left aligned
    // println!("{:-<5}", 444); //right aligned
    // println!("{:0^5}", 444); //centered
    // //fill only works together with an alignment
    // println!("\n\n");

    // //5. sign (showing a + or reserving space for -)
    // println!("sign");
    // println!("{:+}", -444); //always show signs
    // println!("{:-}", 444); //show sign only if negative
    // println!("{: }", -444); //show space where sign should be
    // //only works on numbers
    // println!("\n\n");

    // //6. # (the "alternate" flag)
    // println!("alternate form");
    // println!("{:#x}", -444); //adds 0x prefix
    // println!("{:#b}", 444); //adds 0b prefix
    // println!("{:#o}", 444); //adds 0o prefix
    // println!("{:#?}", vec![1, 2, 3]); //pretty print
    // // what # does depends on the type. it does nothing for many types
    // println!("\n\n");

    // //7. 0 (padding with zeros)
    // println!("padding with zeros");
    // println!("{:06}", -444); //zeros added after sign
    // println!("{:06}", 444);
    // println!("{:#06x}", 255); //after 0x
    // // what # does depends on the type. it does nothing for many types
    // println!("\n\n");

    // //8. precision (decimal places or max length)
    // println!("precision");
    // println!("{:.2}", 3.14159); //2 decimal places
    // println!("{:.0}", 2.7); // rounds off. does not truncate
    // //for strings the max no of characters is truncated if longer and unchanged if shorter
    // println!("{:.3}", "abcdef"); //adds 0o prefix
    // println!("{:.3}", "hi"); //pretty print
    // println!("\n\n");

    // //9. dynamic width and precision
    // println!("dynamic width and precision");

    // let width = 8;
    // println!("{:width$}", 34);
    // println!("{:>width$}", 34);

    // let prec = 4;
    // println!("{:.prec$}", 3.14159); //adds 0o prefix
    // println!("\n\n");

    // //complete example
    // format!("{:*^+#012.3x}", 255);

    // //

    //for loop
    // let a = [10, 20, 30, 40, 50];

    // for element in a {
    //     println!("the value is: {element}");
    // }

    // if true {
    //     println!("it was true!")
    // }
    // let x = five(5);
    // println!("{x}");

    // let y = {
    //     let x = 4;
    //     x + 3
    // };

    // println!("{y}")

    // let x = "word";
    // println!("{}", x);

    // //reassigning a variable via shadowing
    // let x = "second word";

    // // shadowing allows changing the variable type
    // let x = x.len() + 1;
    // println!("{}", x);

    // {
    //     let x = x * 2;
    //     println!("{}", x);
    // }

    // println!("{}", x);
}

// fn five(x: i32) -> i32 {
//     x + 5
// }



// //iterators

// #[cfg(test)]
// mod tests {

//     #[test]
//     fn iterator_test() {
//         let v1 =vec![1, 2, 3];

//         let mut v1_iter = v1.iter();

//         assert_eq!(v1_iter.next(), Some(&1));
//         assert_eq!(v1_iter.next(), Some(&2));
//         assert_eq!(v1_iter.next(), Some(&3));
//         assert_eq!(v1_iter.next(), None);
//     }

// }