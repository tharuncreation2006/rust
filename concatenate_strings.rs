fn concatenate_strings(first: &str, second: &str) -> String {
    let mut result = String::new();

    result.push_str(first);
    result.push_str(second);

    result
}

fn main() {
    let string1 = String::from("Hello, ");
    let string2 = String::from("Rust!");

    // Pass string slices (&str) so the original Strings remain usable.
    let concatenated_string = concatenate_strings(&string1, &string2);

    println!("Concatenated string: {}", concatenated_string);

    // The original strings are still available because they were borrowed.
    println!("Original strings: {}{}", string1, string2);
}
