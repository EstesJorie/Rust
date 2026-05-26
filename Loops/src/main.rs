fn main() {

//     loop {
//         println!("Again and again!");
//     }

    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2; // the value after break will be returned and assigned to result
        }
    };

    println!("The result is {result}");
}
