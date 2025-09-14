fn main() {
    
    //Rihanas first bf
    let rihana = String::from("This is boyfriend number 1 of rihana");
    let rihana_b2 = she_gets_another_bf(rihana);
    let rihana_b3 = rihana_b2;
    //this is the new bf
    // println!("{}", rihana_b2);

    //the old one can go but rihana wont come back to him
    // println!("{}", rihana);
    println!("{}", rihana_b3);
}

//Rihana went on a trip got another bf
fn she_gets_another_bf(str: String) -> String
{
    println!("{}", str);
    return str;
}