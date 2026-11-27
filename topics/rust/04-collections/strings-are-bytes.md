---
title: Chuỗi trong Rust là các byte
tags: [rust, strings, utf-8, article]
date: 2026-11-27
---

# Chuỗi trong Rust là các byte: vì sao không viết được `s[0]`

Liên quan: [[04-collections/strings|4.1 String & &str]] · [[pitfalls]] (#11, #12)

## Điều bất ngờ

Trong Rust, `&word[1..]` có thể làm chương trình dừng đột ngột (panic), còn `word[0]` thì không biên dịch được. Lý do: chuỗi trong Rust là một dãy byte, và một chữ cái có thể chiếm từ 1 đến 4 byte.

Tôi gặp điều này trong một bài tập nhỏ về Pig Latin. Đề bài yêu cầu chuyển chữ cái đầu tiên của từ xuống cuối, ví dụ `first` thành `irst-fay`. Ý tưởng đầu tiên của tôi là cắt từ sau chữ cái thứ nhất bằng `&word[1..]`. Cách này chạy được với `first`, nhưng panic với `Ñandú`.

## Rust lưu văn bản như thế nào

Một `&str` trong Rust luôn dùng mã hóa UTF-8. Trong UTF-8, một chữ cái tiếng Anh chiếm 1 byte, còn các chữ như `Ñ` và `ú` chiếm 2 byte. Một số ký tự, ví dụ emoji, chiếm 4 byte.

Vì vậy `len()` đếm số byte, không phải số chữ cái:

```rust
let a = "first";
let b = "Ñandú";

a.len()            // 5 byte
a.chars().count()  // 5 chữ cái -> bằng nhau, vì mỗi chữ chiếm 1 byte
b.len()            // 7 byte
b.chars().count()  // 5 chữ cái -> khác nhau
```

Các byte của `Ñandú` cho thấy lý do:

```text
b.as_bytes() = [195, 145, 97, 110, 100, 195, 186]
                └── Ñ ──┘  a    n    d   └── ú ──┘
```

## Vì sao cắt chuỗi lại panic

`&b[1..]` nghĩa là "bắt đầu từ byte thứ 1", không phải "bắt đầu từ chữ cái thứ 1". Byte thứ 1 nằm giữa chữ `Ñ`. Nửa chữ cái không phải văn bản hợp lệ, nên Rust dừng chương trình:

```text
byte index 1 is not a char boundary; it is inside 'Ñ' (bytes 0..2) of `Ñandú`
```

Nghĩa là: byte thứ 1 không phải ranh giới giữa hai chữ cái, nó nằm bên trong chữ `Ñ` (byte 0 đến 2).

Với `first`, `&word[1..]` chạy được chỉ là may mắn, vì chữ `f` chiếm đúng 1 byte.

Vì sao Rust cắt theo byte? Vì tốc độ. Với vị trí byte, Rust nhảy thẳng đến đúng chỗ trong bộ nhớ. Muốn tìm "chữ cái thứ 3", Rust phải đọc từ đầu và đếm, vì mỗi chữ có kích thước khác nhau. Rust không che giấu chi phí này. Đó cũng là lý do `word[0]` không biên dịch được: không có cách nào vừa nhanh vừa đúng để lấy "chữ cái thứ 0" theo vị trí.

## Cách làm an toàn

Làm việc với từng chữ cái nguyên vẹn (`char`), và để mỗi chữ tự cho biết nó chiếm bao nhiêu byte.

```rust
let city = "Ñandú";

match city.chars().next() {          // Option<char>
    Some(first) => {
        let size = first.len_utf8(); // usize: 2, vì Ñ chiếm 2 byte
        let rest = &city[size..];    // &str: "andú"
        println!("{first} + {rest}");
    }
    None => println!("chuỗi rỗng"),
}
```

- `chars()` đi qua văn bản từng chữ cái một, không bao giờ cắt đôi một chữ.
- `next()` trả về `Option<char>`, vì chuỗi rỗng không có chữ cái đầu tiên. Rust không có `null`, nên `match` bắt bạn xử lý cả trường hợp này.
- `len_utf8()` cho biết số byte của một `char`. Cắt chuỗi bằng con số đó, và vết cắt luôn nằm giữa hai chữ cái.

## So sánh với JavaScript

JavaScript cũng có vấn đề này, nhưng nó che giấu đi. Khi bạn cắt vào giữa một ký tự, JavaScript trả về văn bản bị hỏng mà không báo lỗi. Rust thì dừng lại và chỉ rõ lỗi nằm ở đâu.

| | JavaScript | Rust |
| --- | --- | --- |
| Một chuỗi được định nghĩa là | dãy giá trị 16-bit, mỗi giá trị là một đơn vị UTF-16 | dãy byte UTF-8, luôn hợp lệ |
| Một ký tự chiếm | 1 hoặc 2 đơn vị | 1 đến 4 byte |
| `.length` / `.len()` đếm | số đơn vị UTF-16 | số byte |
| `s[0]` | chạy được, trả về một đơn vị | không biên dịch được |
| Cắt vào giữa một ký tự | văn bản hỏng, không báo lỗi | panic với thông báo rõ ràng |

Với `Ñandú`, JavaScript trông có vẻ dễ hơn, vì `Ñ` vừa trong một đơn vị UTF-16:

```js
const b = "Ñandú";
b.length     // 5
b.slice(1)   // "andú"
```

Nhưng một emoji cần 2 đơn vị, và cùng đoạn code đó hỏng mà không có cảnh báo nào:

```js
const e = "😀abc";
e.length     // 5, nhưng chỉ có 4 ký tự
e.slice(1)   // "\ude00abc" -> nửa emoji + "abc"
```

Các công cụ an toàn thì giống nhau về ý tưởng ở cả hai ngôn ngữ:

| Việc cần làm | JavaScript | Rust |
| --- | --- | --- |
| Duyệt qua từng ký tự | `for (const ch of s)` hoặc `[...s]` | `s.chars()` |
| Lấy ký tự đầu tiên | `[...s][0]` | `s.chars().next()` |
| Đếm số ký tự | `[...s].length` | `s.chars().count()` |

## Một giới hạn, và những điều cần nhớ

Một `char` là một Unicode code point (một mã ký tự), không phải lúc nào cũng là một chữ như mắt người nhìn thấy. Ví dụ, 👍🏽 (giơ ngón cái kèm màu da) gồm 2 code point. Cả `chars()` của Rust lẫn `[...s]` của JavaScript đều không giữ chúng đi cùng nhau. Trường hợp đó cần một thư viện xử lý grapheme, ví dụ crate `unicode-segmentation` trong Rust.

Những điều cần nhớ:

1. `len()` đếm số byte, không phải số chữ cái.
2. `&s[a..b]` dùng vị trí byte, và vị trí sai sẽ gây panic.
3. Dùng `chars()` khi làm việc với chữ cái.
4. Dùng `len_utf8()` khi cần biết một chữ chiếm bao nhiêu byte.
5. Kiểm thử với văn bản không phải ASCII, ví dụ `Ñandú`, `Đức` hoặc một emoji. Nếu chỉ test với ASCII, bạn sẽ không thấy lỗi này.

Tôi đã kiểm tra mọi kết quả trong bài bằng cách chạy code với `rustc` và Node.js.

Đọc thêm (tiếng Anh):

- [The Rust Book, ch. 8.2: Storing UTF-8 Encoded Text with Strings](https://doc.rust-lang.org/book/ch08-02-strings.html)
- [Rust standard library: `char::len_utf8`](https://doc.rust-lang.org/std/primitive.char.html#method.len_utf8)
- [MDN: `String.length`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/String/length)
- [ECMAScript spec: The String Type](https://tc39.es/ecma262/#sec-ecmascript-language-types-string-type)
