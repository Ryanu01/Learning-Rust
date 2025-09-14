use std::io::{self};

fn main() {
    let tup: (i32, f64, u8) = (500, 1.5, 6);

    let (x, y, z) = tup;
    println!("{}, {}, {}", x, y, z);

    let months = ["January", "February", "March", "April", "May", "June", "July",
    "August", "September", "October", "November", "December"];

    println!("{}", months[0]);

    // let a = [3; 5];
    
    // for num in a {
    //     println!("{}", num);
    // }   

    iterate_through_arrya();
    let x =  plus_one(4);
    println!("{}", x);
    conditions(4);
    
}

fn plus_one(x: i32) -> i32 {
    x + 1
}

fn iterate_through_arrya() {

    let a = [1, 2, 3, 4, 5];

    println!("Please enter an array index");
    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("failed to read line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a[index];

    println!("The value of the element at the index {} is: {}", index
    , element);
}


fn conditions(x: i32) {
    if x < 5 {
        println!("condition was true");
    } else {
        println!("Condition was false");
    }
}