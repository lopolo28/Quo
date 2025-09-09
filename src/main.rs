use std::{
    env::args,
    io::{self, Write},
};

fn double_pipe_line(input: &str) -> Vec<&str> {
    input.split("||").collect()
}

fn parse_lines(input: &str) -> Vec<&str> {
    input
        .split(';')
        .filter(|s| !s.is_empty())
        .map(|s| s.trim())
        .collect()
}

fn run_file(last: Option<String>) -> ! {
    todo!()
}

fn run_repl() {
    println!("REPL Quo");
    println!("help - print help\nexit - exit Repl");

    loop {
        print!(">> ");
        io::stdout().flush().unwrap();

        let reader = std::io::stdin();
        let mut buf = String::new();

        _ = reader.read_line(&mut buf).unwrap_or(0);

        if buf.trim() == "exit" {
            break;
        }
        if buf.starts_with("help") || buf.starts_with("?") {
            let spl:Vec<&str> = buf.split_ascii_whitespace().collect();
            if buf.trim() == "help" {
                println!("Quo v. 0.0.1");
                println!(
                    "variable_decl   ::= (\"let\" | \"mlet\") IDENT \":\" type \"=\" expression \";\" ;"
                );
                println!("inferred_decl   ::= IDENT \":=\" expression \";\" ;");
                println!("function_decl   ::= full_function | inline_function ;");
                println!(
                    "full_function   ::= \"Fn\" IDENT \"(\" parameters? \")\" \":\" type \"{{\" \"ret\" expression \";\" \"}}\" ;"
                );
                println!(
                    "inline_function ::= \"fn\" IDENT \"(\" parameters? \")\" \":\" type \"=>\" expression \";\" ;"
                );
            } else {       
                for i in &spl[1..] {
                    println!("{i}")
                }
            }
        }
    }
}

fn main() {
    let mut arg = args();

    if arg.len() == 1 {
        run_repl();
    } else {
        run_file(arg.next_back());
    }
}
