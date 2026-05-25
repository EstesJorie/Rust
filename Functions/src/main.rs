fn hello() {
    println!("Hello, Rust!");
}

fn tell_height(height: f32){
    println!("The height is: {} meters", height);
}

fn human_id(name: &str, age: u32, height: f32) {
    println!("Name: {}, Aged: {}, Height: {}", name, age, height);
}

fn add(a: i32, b: i32) -> i32 { // should return an i32 value
    a + b // the last expression is returned
}

fn return_bmi(weight_kg: f32, height_m: f32) -> f32 {
    weight_kg / (height_m * height_m) // BMI calculation
}

fn main() {
    hello(); // calling the function
    tell_height(1.75); // calling the function with an argument
    human_id("Alice", 30, 1.75); // calling the function with multiple arguments

    let x = {
        let price=5;
        let qty=10;
        price * qty // the last expression is returned
    };
    println!("The value of x is: {}", x);

    let y: i32 = add(4, 6); // assign the result of add to y
    println!("The value of y is: {}", y);
    println!("The value from the function is: {}", add(4, 6)); 
    println!("The BMI is: {:.2}", return_bmi(70.0, 1.75));
}

