fn main() {
    let mut s = String::new();
    s.push_str("HEllo world");

    println!("{}", s);

    let mut s1 = s;
    s1.push_str("HEllo");

    println!("{}", s1);
    s1 = String::from("AHwjdajD");
    println!("{}", s1);


    //Ownership and functions

    let str = String::from("hello"); //str remains in the scope
    takes_ownership(str); //str's value moves into the function
                          //and is no longer valid here


    // println!("Str printed in main function {}", str); // moved throws error
    let x = 5; // x comes into the scope

    makes_copt(x); // Because i32 implements the copy state
    //x does not move into the function but rather gets copied
    println!("X printed from the main function {}", x);

    let _some_str = gives_ownership();
    println!("{}", _some_str);   

    let _some_str2 = String::from("Hell");

    let _some_str3 = takes_and_gives_back_ownership(_some_str); 

    println!("{}", _some_str2);   
    println!("{}", _some_str3);   
}


fn takes_and_gives_back_ownership (str: String) -> String {
    return str;
}   

fn gives_ownership() -> String {
    let s = String::from("hello");

    return s;
}

fn takes_ownership(str: String) {
    println!("{}", str);
}


fn makes_copt(val: i32) {
    println!("{}", val);
}