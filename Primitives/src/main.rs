fn main() {
    let x: i32 = -42; //signed integer
    let y: u64 = 100; //positive only
    println!("Signed integer: {} \nUnsigned integer: {}", x, y);

    let e: i32 = 2147483647; //max value for i32
    let i: i64 = 9223372036854775807; //max value for i64
    println!("Max i32: {} \nMax i64: {}", e, i);

    let pi: f64 = 3.14159; //floating point number
    println!("Value of pi: {}", pi);

    let is_snowing: bool = true;
    println!("Is it snowing? {}", is_snowing);

    let letter: char = 'a';
    println!("The first letter is: {}", letter);
}
