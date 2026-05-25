fn main() {
    let nums: [i32; 5] = [1, 2, 3, 4, 5]; //array of integers
    println!("Array of integers: {:?}", nums);

    let fruits: [&str; 3] = ["Apple", "Banana", "Cherry"]; //array of strings
    println!("Array of fruits: {:?}", fruits);
    println!("Fruits: {}", fruits[0]);

    let human: (String, i32, bool) = ("Alice".to_string(), 30, false);
    println!("Human Tuple: {:?}", human);

    let mix = ("James", 23.2, true, [1,2,3,4,5]);
    println!("Mixed Tuple: {:?}", mix);

    let number_slices:&[i32] = &[1,2,3,4,5];
    println!("Number Slice: {:?}", number_slices);

    let animal_slices:&[&str] = &["Lion", "Elephant", "Crocodile"];
    println!("Animal Slice: {:?}", animal_slices);

    let book_slices:&[String] = &["The Great Gatsby".to_string(), "To Kill a Mockingbird".to_string(), "1984".to_string()];
    println!("Book Slice: {:?}", book_slices);

    let mut stone_cold: String = String::from("Hell, "); //stored on Heap
    println!("Stone Cold says: {}", stone_cold);
    stone_cold.push_str("Yeah!"); //modifying stone_cold 
    println!("Stone Cold says: {}", stone_cold);

    let string: String = String::from("Hello, World!");
    let string_slice: &str = &string[0..5]; // string slice referencing the var string
    println!("String Slice: {:?}", string_slice);
}
