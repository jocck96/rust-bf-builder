fn compile_bf_to_c(code: &str) -> String {
    let mut c_source = String::from("#include <stdio.h>\nint main() {\nchar array[30000] = {0};\nchar *ptr = array;\n");
    for char in code.chars() {
        match char {
            '>' => c_source.push_str("  ++ptr;\n"),
            '<' => c_source.push_str("  --ptr;\n"),
            '+' => c_source.push_str("  ++*ptr;\n"),
            '-' => c_source.push_str("  --*ptr;\n"),
            '.' => c_source.push_str("  putchar(*ptr);\n"),
            _ => {}
        }
    }
    c_source.push_str("return 0;\n}\n");
    c_source
}

fn main() {
    let bf = "+++++.";
    println!("Compiled C code:\n{}", compile_bf_to_c(bf));
}
