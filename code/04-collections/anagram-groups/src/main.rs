use std::collections::HashMap;

fn main() {
    let words: Vec<String> = vec![
        String::from("eat"),
        String::from("tea"),
        String::from("tan"),
        String::from("ate"),
        String::from("nat"),
        String::from("bat"),
    ];
    let groups = group_anagrams(words);
    println!("groups: {:?}", groups);
}

fn group_anagrams(words: Vec<String>) -> Vec<Vec<String>> {
    let mut boxes: HashMap<Vec<char>, Vec<String>> = HashMap::new();
    println!("boxes: {:?}", boxes);

    for word in words {
        let mut letters: Vec<char> = word.chars().collect();
        println!("letters: {:?}", letters);

        letters.sort();
        boxes.entry(letters).or_default().push(word);
    }
    let group: Vec<Vec<String>> = boxes.into_values().collect();
    group
}
