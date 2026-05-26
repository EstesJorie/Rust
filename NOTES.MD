## Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s 
```

Then follow the instructions.

> `rustup update` = will update Rust to latest version

## First Rust Program

Rust files have the `.rs` extension. The main entrypoint is the main function. To define the main function and to print Hello, world! , you type:

```rust
fn main(){
    println!("Hello, world!")
}
```

To run this program in your terminal you then type `rustc [file].rs`. This will compile your rust code and spit out an executable which can then be ran via `./[file]`.

## First Program via Cargo

You can use Cargo package manager to create your program. To do this type:

```bash
cargo new [projectName]
```

> Cargo prefers package names in **snake_case** or **kebab-case**

This will create a binary package, containing the following:

* `src/` - Source code w/ `main.rs`
* `.gitignore`- 
* `Cargo.toml` - Project settings

Then to compile this project via cargo. First change your directory into the package folder and then run `cargo run`. This will compile and then run your file. 

## Primitive / Scalar Data Types

There are **four** primitive data types in Rust.

### Integer
Rust has signed (can hold *positive* and *negative* values) and unsigned integer (*positive* values only) types of different sizes

**Signed integers**:
* i8
* i16
* i32
* i64
* i128

**Unsigned integers**:
* u8
* u16
* u32
* u64
* u128

Below is an example of these:

```rust
fn main() {
    let x: i32 = -42; //signed integer
    let y: u64 = 100; //positive only
    println!("Signed integer: {} \nUnsigned integer: {}", x, y);
}
```

Here, the `{}` is a placeholder for the `x` and `y` variables. 


> The i32 can take 32 bits of data. The range of i32 is -2^31 to 2^31

```rust
let e: i32 = 2147483647; 
let i: i64 = 9223372036854775807; 
println!("Max i32: {} \nMax i64: {}", e, i);
```

This will print:
```bash
Max i32: 2147483647 
Max i64: 9223372036854775807
```

> The unsigned int's are slightly larger than the signed ints

### Floats

There are two types of floats:
* `f32`
* `f64`

```rust
let pi: f64 = 3.14159; 
```

### Boolean

Values that are either `true` or `false`.

```rust
let is_snowing: bool = true;
```

### Character Type

Repreents a single unicode scalar value. 

```rust
let letter: char = 'a';
```

## Compound Data Types

There are four categories of compound data types in Rust.

### Arrays

Fixed size collection of elements of the same type (homogenous types).

```rust
let nums [i32; 5] = [1,2,3,4,5];
println!("Array of integers: {:?}", nums);
```

Here, the variable `nums` requires two arguments; first the data type of the array, and the second the size of the array.

> The `:?` is formatting

This is an example of an incorrect array:

```rust
let mix = [1,2.3,"Apple", true];
println!("Mixed array: {:?}", mix);
```

An array of strings looks like the following:

```rust
let fruits: [&str; 3] = ["Apple", "Banana", "Cherry"];
println!("Array of fruits: {:?}", fruits);
```

> Here the `&str` is a reference to a string, not a string itself

To access specific elements of an array, you can do:

```rust
println!("Fruit: {:?}", fruits[0]);
```

This will return the first element of our array which is ***Apple***

### Tuples

Contains heterogenous collection of elements of a fixed size.

```rust
let human: (String, i32, bool) = ("Alice".to_string(), 30, false)
```

Here, the `string: "Alice"` is not actually a string, and thus we need to convert this into a string data type via `.to_string()` method.

You can also have a mixed tuple with other compound data types:

```rust
let mix = ("James", 23.2, true, [1,2,3,4,5]);
println!("Mixed Tuple: {:?}", mix);
```

Rust will automatically determine the type of this tuple if left undefined, and the expected result is:

```bash
Mixed Tuple: ("James", 23.2, true, [1, 2, 3, 4, 5])
```

### Slices

Dynamically sized view into a contiguous sequence of elements.

> **Contigous** = uninterrupted, next-to-each-other

```rust
let number_slices:&[i32] = &[1,2,3,4,5];
println!("Number Slice: {:?}", number_slices)
```

The `&` makes the array of integers into a ***slice***. 

```rust
let animal_slices:&[&str] = &["Lion", "Elephant", "Crocodile"];
println!("Animal Slice: {:?}", animal_slices);
```

### Strings

Strings are expandable. They are also an *owned string type* meaning that they hold the memory for their contents on the heap. When out of scope, they will automatically free up their memory. 

```rust
let mut stone_cold: String = String::from("Hell, "); 
println!("Stone Cold says: {}", stone_cold);
stone_cold.push_str("Yeah!"); 
println!("Stone Cold says: {}", stone_cold);
```

Here the String `stone_cold` is designed as mutuable via the `mut` keyword. Here, the `String::from(string)` creates a String from a ***literal string of characters***. In the example above, the stone_cold String is first set to `"Hell, "`. The method `push_str` then appends a String slice (`&str`) to the existing string. In our case adding `"Yeah!"`. Therefore, you should expect to see:

```bash
Stone Cold says: Hell,
Stone Cold says: Hell, Yeah!
```

> Note: All data types are **immutable** by default in Rust

### String Slice (`&str`)

Stored on the stack. It is a reference to a portion of a string that is stored within code. They are *immutable* and used to reference String Literals or Substrings without needing to copy or own the data. They also have a specific, non-defined size. 

```rust
let string: String = String::from("Hello, World!");
let string_slice: &str = &string[0..5];
println!("String Slice: {:?}", string_slice);
```

Here, the variable `string_slice` refers to the string variable, we have not copied the variable. We can also use the index to determine what we want in the string slice via `[]`. In case, we are going from position zero to five (`[0..5]`)which gives us ***Hello***. 

## Functions

Any function in Rust starts with the keyword `fn` followed by its name, then parentheses, and then a brace/curly brackets. 

```rust
fn name(){
    // some code here
}
```

> Note: All functions/variables should be written in either *snake_case* or *kebab-case*

Below is an example of printing "Hello, Rust", but first we create a function called `hello` and then can call this function within our `main` function. 

```rust
fn hello() {
    println!("Hello, Rust!");
}

fn main() {
    hello(); // calling the hello function
}
```

In most programming languages, you must declare your function above the place in which it is called. In Rust, we do not need to do this but it is a good practice to do so,  this is known as **Hoisting**. 

You can insert input values into your function, these are known as **Arguments**. This enables us to define specific values into our functions at different locations of our code. 

```rust
fn tell_height(height: f32){
    println!("The height is: {} meters", height);
}


fn main() {
    tell_height(1.75); 
}
```

Here, we are calling our tell_height function with a specific value of 1.75. This is essentially the same as doing:

```rust
let height: f32 = 1.75
println!("The height is {} meters", height);
```

We can also have multiple arguments in our function:

```rust
fn human_id(name: &str, age: u32, height: f32) {
    println!("Name: {}, Aged: {}, Height: {}", name, age, height);
}

fn main() {
    human_id("Alice", 30, 1.75); 
}
```

### Expressions and Statements

Functions can return values, not just printing lines! But, we need to cover expressions and statements first.

* **Expression** = Anything that returns a value
* **Statement** = Anything that does not return a value 

For instance, any number (i.e. `5`) is considered to be an expression. ***Boolean*** values are also expressions, so are functions that evaulate to something (`add(3,4)`). Condtionals are also considered to be expressions (`if condition {val1} else {val2}`).

Below is an example within code:

```rust
fn main() {
    let x = {
        let price=5;
        let qty=10;
        price * qty 
    };
    println!("The value of x is: {}", x);
}
```

Here, the variable `x` is the result of the variables inside of it. It has a price, and a quantity, and we then return the result of the price multipled quantity. An expression that evaluates to a certain mathematical operation , will evaulate to the last line within the expression. This means that last line of the variable above `price * qty` does not require a semi-colon to close it.

> **This is a specific feature of Rust, and is not common place in other programming languages**

We can extend this to *functions* as well. 

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b 
}
```

Here, the function adds two numbers of type `i32`, and is expected to return the type of `i32`. This is designed by the `-> i32`. We can also assign a variable with the result of this new function.

```rust
let y: i32 = add(4, 6);
```

We can also call the add function directly:

```rust
println!("The value from the function is: {}", add(4, 6)); 
```

Fundamentally the result is the same, but the methods about getting this result is different.

```bash
The value of y is: 10
The value from the function is: 10
```

On the other hand, statements almost always end with semi-colons. For instance we cannot do:

```rust
let y = let x = 10;
```

As the variable `x` does not return anything so it cannot be assigned to another statement. Variable delcarations, function defintions, and control flow statements are statements. 

## Ownership

In Rust, every value has a single owner. Every variable has one value, and it is its sole owner. 

There are three important rules for Ownership:

1. Each value has an *owner*
2. There can only be one *owner* at a time
3. When the owner goes out of scope, the value is ***dropped***

```rust
fn calc_length(s: &String) -> usize {
    s.len()
}

fn main() {
    let s1 = String::from("RUST"); 
    let len = calc_length(&s1);
    println!("The length of string {} is: {}", s1, len);
}
```

Here, we have created a variable called `s1` which is the String **RUST**. The string is only owned by `s1`. We want to calculate the length of this string, so we have created a function to calculate this length (`calc_length`). This function takes a reference to a string `s` and returns an unsigned size as its return type. We then invoke this new function in the main function, passing the reference to the owner `s1` in the function. So, we have not passed the ownership but just accessed the string. 

We can pass ownership of this `s1` variable to a new variable `s2` via:

```rust
let s2 = s1;
```

Which means that s1 no longer owns the RUST string which we can see when running `println!("{}", s1);.

```bash
error[E0382]: borrow of moved value: `s1`
  --> src/main.rs:12:20
   |
 6 |     let s1 = String::from("RUST");
   |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
...
10 |     let s2 = s1;
   |              -- value moved here
11 |
12 |     println!("{}", s1);
   |                    ^^ value borrowed here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
10 |     let s2 = s1.clone(); // transfer ownership to s2
```

## Borrowing and References

You can create references by borrowing a value from its original value without taking ownership which not only makes it safe but also efficient. 

> Note: There can be immutable and mutable references in Rust

To create a reference you add `&` to the variable you are referring to. For instance:

```rust
let _x: i32 = 5;
let _r = &_x;
```

The variable `_r` is simply a reference to the `_x` variable instead of transferring ownership and copying the value across. It is not the owner of the value, it just borrows the value. 

We can also modify the value `_x` by using this reference to it via `_r`. First, we must make both the reference `_r` and the original variable mutable.

```rust
let mut _x: i32 = 5;
let _r = &mut _x;
```

We can then modify our value of `_x` via this reference

```rust
    *_r += 1; 
    *_r *= 4; 
```

This results in the value of `_x` being 24. 

### Structs

Structs are a data structure that allow you to group multiple fields together under one name. Lets create a new Struct called BankAccount:

```rust
struct BankAccount {
    owner: String,
    balance: f64,
}
```

This struct has two members (`owner` and `balance`). We can now to add methods to this Struct to get it to do things for us. To implement this struct we use the `impl` keyword followed by the Struct name.

```rust
impl BankAccount{
    // methods and logic live here
}
```

However within our implementation we need to be able to actually reference the members of this struct. To do this we use `&self`which allows us to access to the values of the members of this struct. For instance:

```rust
fn check_balance(&self){
    println!("{}'s account balance: ${}", self.owner, self.balance);
}
```

When we go to use this check_balance function within our programme, it'll allow to actually use the values we initalise our Struct with. 

```rust
fn main() {
    let mut account = BankAccount {
        owner: "Alice".to_string(),
        balance: 1055.55,
    };

    account.check_balance();
}
```

```bash
Alice's account balance: $1055.55
```

We can extend this by creating a function to withdraw an amount from a bank account.

```rust
fn withdraw(&mut self, amount: f64){
    println!("Withdrawing {} from {}'s account", amount, self.owner)
    self.balance -= amount;
    println!("New balance: {}", self.balance);
}
```

This function ensures that we do not have simulatenous mutuable access to the account and immutable access for reading the owner's name. The mutuable reference to self ensures this mutable access. On the other hand, the check balance function does not need mutuable access to the owners balance as we do not want to modify the balance just simply check it. 

Therefore, our whole implementation looks like this:

```rust
impl BankAccount {
    fn withdraw(&mut self, amount: f64){
        println!("Withdrawing ${} from {}'s account", amount, self.owner);
        self.balance -= amount;
        println!("New balance: ${}", self.balance);
    }

    fn check_balance(&self) {
        println!("{}'s account balance: ${}", self.owner, self.balance);
    }
}
```

We can use this Struct and its functions as such:

```rust
fn main() {
    let mut account = BankAccount {
        owner: "Alice".to_string(),
        balance: 1055.55,
    };

    account.check_balance();

    account.withdraw(50.41);

    account.check_balance();
}
```

First, we create the `BankAccount` for Alice via the `let mut account` being equal to the BankAccount struct. We then can do the immutable balance check, then withdraw some amount from Alice's account, and finally check the balance again. Which yields:

```bash
Alice's account balance: $1055.55
Withdrawing $50.41 from Alice's account
New balance: $1005.14
Alice's account balance: $1005.14
```

## Variables and Mutability

By default, variables are immutable by default meaning its value cannot be change after it has been assigned. 

```rust
fn main() {
    let _a = 5;
    println!("The value of a is: {}", _a);
    _a = 10;
    println!("The value of a is: {}", _a);
}
```

We give the variable `_a` the value of 5, and then we try and overwrite this with a new value of 10. The Rust complier will not like this:

```bash
error[E0384]: cannot assign twice to immutable variable `_a`
 --> src/main.rs:6:5
  |
4 |     let _a = 5;
  |         -- first assignment to `_a`
5 |     println!("The value of a is: {}", _a);
6 |     _a = 10;
  |     ^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
4 |     let mut _a = 5;
  |         +++
```

> To be able to overwrite this variable we must give the `_a` variable the `mut` keyword.

## Constants

> Note: To initalise a project within a folder run `cargo init`

Constants are immutable but we ***cannot*** use the `mut` keyword with constants. To declare a constant, we first type `const` followed by its data type and finally its the name. We should also name our constants in captial letters.

```rust
const Y: i32 = 10;
```

Constants can be declared within any scope. For instance, we can declare a constant in the global scope and then use it our functions.

```rust
const PI: f64 = 3.141592653589793;

fn circumference(radius: f64) -> f64 {
    2.0 * PI * radius
}

fn main() {
    println!("The circumference of a circle with radius 5 is: {}", circumference(5.0));
}
```

***Or***:

```rust

const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() {
    println!("Three hours in seconds is: {}", THREE_HOURS_IN_SECONDS);
}
```

## Shadowing

You can declare a new variable with the same name as the previous variable. The first variable is therefore ***shadowed*** by the second one, which is what the compiler will see.

```rust
fn main() {
    let x = 5; 

    let x = x + 1; 

    println!("The value of x is: {x}");
}
```

Here the first variable `x=5` is then shadowed by the second `x` variable which increments the original value by one. The compiler will only see the second variable, and therefore we can say that the second variable shadows the first one.

```rust
fn main() {
    let x = 5; 

    let x = x + 1; 

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");
}
```

Having a different code block results in the second `x` variable been shadowed by the new `x = x*2` variable. Therefore, we would expect to see:

```bash
The value of x in the inner scope is: 12
The value of x is: 6
```

> Note: Shadowing is not the same as marking a variable as `mut`

## Comments

Comments allow us to make notes about the purpose of particular functions or specific lines of code do. They are ignored by the compiler.

There are two types of comments:

* One Line Comment = Use `//`
* Multi-Line Comment = Use `/* */`

```rust
// This is a single line commment.

/*
This is a multi-line comment.
It can span multiple lines.
*/
```

## Control Flow

### If / Else Expressions

An `if` expression allows us to branch our code depending on conditions. If a condition is meet then we run the code, and if it is not then we skip it. 

```rust
fn main() {
    let age: u16 = 18;

    if age >= 18 {
        println!("You are an adult.");
    } else {
        println!("You are not an adult.");
    }
}
```

We can also have multiple conditions with an `else` expression:

```rust
fn main() {
    let num: u16 = 6;

    if num % 4 == 0 {
        println!("number is divisible by 4");
    } else if num % 3 == 0 {
        println!("number is divisible by 3");
    } else if num % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
}
```

> Note: The `%` is the ***modulo*** function

We can also use `if` in a `let` statement:

```rust
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };
    println!("The value of number is: {number}");
}
```

If the condition is set to true then we will get the number five, but if the condition is false then we will get the number six. It should be noted that we cannot different types in our if and else in our statement. For example:

```rust
let condition = false;
let number = if condition {5} else {"six"};
```

This will cause a type error as the number six is a `&str` and the compiler expects an integer.

## Loops

Rust provides three types of loops:

1. Loop
2. While
3. For

### Loop

The loop keyword is an unconditional loop which tells Rust to execute a block of code repeatedly, until we tell it to stop:

```rust
loop {
    println!("Again and again!");
}
```

```rust
fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2; 
        }
    };

    println!("The result is {result}");
}
```

We can use a `loop` to retry an operation that might fail. The code above exemplifies this concept, we set a counter variable equal to zero, and then use the loop to increment the counter until we hit the tenth iteration wherein break out of the control flow and multiply our counter value by 2 and apply it to the `result` variable.