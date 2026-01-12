use std::path::Path;
use std::io::{BufRead, BufReader};
use std::fs;


fn main() {
    println!("Hello, world!");
    let result = tokenize(&"/Users/derekzhu/Code/Quant/jxson/tests/step1/invalid.json".to_string());
    println!("invalid result: {}", result);

    let result2 = tokenize(&"/Users/derekzhu/Code/Quant/jxson/tests/step1/valid.json".to_string());
    println!("valid result: {}", result2);
}

pub fn tokenize(file_path: &String) -> bool{
    let path = Path::new(file_path);
    let file = fs::File::open(path).expect("Could not open file");
    let mut reader = BufReader::new(file);

    let mut buf = String::new();
    let mut t_stack: Vec<String> = Vec::new();
    let mut line = 0;

    loop {
        buf.clear();
        let l = reader.read_line(&mut buf).expect("Could not read from buffer");
        
        if l == 0 {
            break;
        }
        line += 1;

        let mut str_token: String = "".to_string();
        for c in buf.chars() {
            if c != '{' && c != '}' {
                str_token.push(c);
            } else {
                if !str_token.is_empty() {
                    t_stack.push(std::mem::take(&mut str_token));
                    str_token.clear();
                }

                if c == '{' {
                    t_stack.push("{".to_string());
                } else if c == '}' {
                    while let Some(top) = t_stack.pop() {
                        if top == "{" {
                            break;
                        }
                    }
                }  
            }
        }
    }
    t_stack.is_empty() && line != 0
}