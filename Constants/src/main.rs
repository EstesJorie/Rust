// Constants

const PI: f64 = 3.141592653589793;

const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn circumference(radius: f64) -> f64 {
    2.0 * PI * radius
}

fn main() {
    println!("The circumference of a circle with radius 5 is: {}", circumference(5.0));

    println!("Three hours in seconds is: {}", THREE_HOURS_IN_SECONDS);
}
