fn calc_length(s: &String) -> usize {
    s.len()
}

// fn main() {
//     let s1 = String::from("RUST"); //the owner is s1
//     let len = calc_length(&s1); //pass the reference of s1 to the function
//     println!("The length of string {} is: {}", s1, len);

//     let s2 = s1; // transfer ownership to s2

//     println!("The length of string {} is: {}", s2, calc_length(&s2)); // we can still use s2 to calculate the length

// }

fn main(){
    let s1 = String::from("RUST"); //the owner is s1
    let len = calc_length(&s1); //pass the reference of s1 to the function

    println!("The length of string {} is: {}", s1, len);
}

fn print_lost(s: &String) {
    println!("The string is: {}", &s1);
}