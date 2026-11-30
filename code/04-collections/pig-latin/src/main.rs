fn main() {
    let sentence = "first apple";
    let mut tray: Vec<String> = Vec::new();
    for part in sentence.split_whitespace() {
        let result = pig_latin(part);
        tray.push(result)
    }
    let all: String = tray.join(" ");
    println!("{:?}", all);
}

fn pig_latin(sentence: &str) -> String {
    let first: Option<char> = sentence.chars().next();
    match first {
        Some(c) => {
            // c -> "f"
            if "aeiou".contains(c.to_ascii_lowercase()) {
                let result = format!("{sentence}-hay");
                result
            } else {
                let size = c.len_utf8();
                let result = &sentence[size..];
                let result = format!("{result}-{c}ay");
                result
            }
        }
        None => String::new(),
    }
}
