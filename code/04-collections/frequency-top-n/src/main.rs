use std::collections::HashMap;

fn main() {
    let text = "the cat and the dog and the bird";
    let result = top_n(text, 2);
    println!("{:?}", result)
}

fn top_n(text: &str, n: usize) -> Vec<(&str, usize)> {
    let split = text.split_whitespace();
    let mut count: HashMap<&str, usize> = HashMap::new();
    for word in split {
        *count.entry(word).or_insert(0) += 1;
    }
    let mut group: Vec<(&str, usize)> = count.into_iter().collect();
    group.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    group.truncate(n);
    group
}
