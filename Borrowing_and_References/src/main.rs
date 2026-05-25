

fn main() {
    let mut _x: i32 = 5;
    let _r = &mut _x; // r is a reference to x

    *_r += 1; // we can modify x through the reference r
    *_r *= 4; 

    println!("The value of x is: {}", _x);

}
