fn main() {
    let sentence = "first"; 
    let result = pig_latin(sentence);
    println!("result:{}", result);
}

fn pig_latin(sentence: &str) -> String {
    let first: Option<char> = sentence.chars().next();
    println!("first:{:?}", first);
    match first {
        Some(c) => {
            if "aeiou".contains(c){
                format!("{sentence}-hay");
            }else {
                let size = first.len_utf8();
                format!("{sentence[size..]}-{first}ay");
            }
        }
         None => println!("empty text"),
    }
    String::new()
}