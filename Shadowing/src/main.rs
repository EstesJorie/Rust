// Shadowing

fn main() {
    let x = 5; // the first variable

    let x = x + 1; // the second variable shadows the first one

    {
        let x = x * 2; // the third variable shadows the second one in this inner scope
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}
