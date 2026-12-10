use rust_app::{Calculator, StringUtils, ArrayUtils, AppConfig, fibonacci, is_prime};

fn main() {
    // Load and print configuration
    let config = AppConfig::new();
    config.print_info();
    println!();

    // Math examples
    println!("=== Calculator ===");
    println!("5 + 3 = {}", Calculator::add(5, 3));
    println!("10 - 4 = {}", Calculator::subtract(10, 4));
    println!("6 * 7 = {}", Calculator::multiply(6, 7));
    match Calculator::divide(20, 4) {
        Ok(result) => println!("20 / 4 = {}", result),
        Err(e) => println!("Error: {}", e),
    }
    println!("2^8 = {}", Calculator::power(2, 8));
    println!();

    // Math utilities
    println!("=== Math Utilities ===");
    println!("Fibonacci(12) = {}", fibonacci(12));
    println!("Is 17 prime? {}", is_prime(17));
    println!("Is 20 prime? {}", is_prime(20));
    println!();

    // String utilities
    println!("=== String Utilities ===");
    let text = "hello world";
    println!("Original: {}", text);
    println!("Reversed: {}", StringUtils::reverse(text));
    println!("Uppercase: {}", StringUtils::to_uppercase(text));
    println!("Capitalized: {}", StringUtils::capitalize(text));
    println!("Word count: {}", StringUtils::word_count(text));
    println!();

    // Array utilities
    println!("=== Array Utilities ===");
    let numbers = vec![3, 7, 2, 9, 1, 5];
    println!("Array: {:?}", numbers);
    println!("Sum: {}", ArrayUtils::sum(&numbers));
    println!("Average: {:.2}", ArrayUtils::average(&numbers));
    println!("Max: {:?}", ArrayUtils::max(&numbers));
    println!("Min: {:?}", ArrayUtils::min(&numbers));
    println!("Unique: {:?}", ArrayUtils::unique(&[3, 1, 2, 1, 3]));
}
