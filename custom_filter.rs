// A condition that keeps numbers greater than or equal to min_value.
struct FilterCondition {
    min_value: i32,
}

impl FilterCondition {
    fn is_match(&self, item: &i32) -> bool {
        *item >= self.min_value
    }
}

// Returns a new vector containing only the items that match the condition.
// This beginner-friendly version uses a for loop and does not use closures.
fn custom_filter(items: &[i32], condition: &FilterCondition) -> Vec<i32> {
    let mut filtered_items = Vec::new();

    for item in items {
        if condition.is_match(item) {
            filtered_items.push(*item);
        }
    }

    filtered_items
}

fn main() {
    let numbers = vec![5, 12, 8, 20, 3, 15, 10];

    let condition = FilterCondition {
        min_value: 10,
    };

    let filtered_numbers = custom_filter(&numbers, &condition);

    println!("Original numbers: {:?}", numbers);
    println!("Minimum value: {}", condition.min_value);
    println!("Filtered numbers: {:?}", filtered_numbers);
}
