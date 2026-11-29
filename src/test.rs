#[test] 
fn check_ast_and_ir() {
    use std::fs::{read_dir, read_to_string, write, exists, read};

    use crate::arena::Arena;
    use crate::ir_lowerer::lower_function;
    use crate::lexer::Lexer;
    use crate::parser::{Fragment, parse_file, ParseError};
    use crate::assembly_lowerer;
    use std::collections::HashMap;

    for entry in read_dir("./inputs").unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();

        if path.is_file() {
            if let Some(ext) = path.extension() {
                if ext == "dl" {
                    let file = read_to_string(&path).unwrap();
                    let mut tokenizer = Lexer::new(file.as_bytes());
                    let arena = Arena::new();

                    let mut ast = String::new();
                    let mut ir = String::new();
                    let mut instructions = Vec::new();

                    let mut function_calls = Vec::new();

                    let mut frag = parse_file(&mut tokenizer, &arena, path.to_str().unwrap());
                    while let Ok(fr) = frag {
                        ast += &format!("{:?}", fr);

                        if let Fragment::ASTfunction(func) = fr {
                            let cf = lower_function(&arena, &func, &HashMap::new(), &HashMap::new(), &HashMap::new()).unwrap();
                            ir += &format!("{:?}", cf);
                            assembly_lowerer::lower_function(&cf, &mut instructions, &arena, &arena, &mut function_calls);
                        }
                        frag = parse_file(&mut tokenizer, &arena, path.to_str().unwrap());
                    }
                    if !matches!(frag, Err(ParseError::EndOfFile)) {
                        frag.unwrap();
                    }
                    let output_path = format!("./inputs/{}", path.file_stem().unwrap().to_str().unwrap());

                    if exists(format!("{}.ast", output_path)).unwrap() {
                        let ast_file = read_to_string(format!("{}.ast", output_path)).unwrap();
                        if ast_file != format!("{}", ast) {
                            panic!("AST comparison failed! FUNCTION: \n{}\nPATH: {}, \n\nOLD: \n{}\n\nNEW: \n{}\n", file, path.to_str().unwrap(), ast_file, ast);
                        }
                    }
                    if exists(format!("{}.ir", output_path)).unwrap() {
                        let ir_file = read_to_string(format!("{}.ir", output_path)).unwrap();
                        if ir_file != format!("{}", ir) {
                            panic!("IR comparison failed! FUNCTION: \n{}\nPATH: {}, \n\nOLD: \n{}\n\nNEW: \n{}\n", file, path.to_str().unwrap(), ir_file, ir);
                        }
                    }
                    if exists(format!("{}.asm", output_path)).unwrap() {
                        let asm_file = read(format!("{}.asm", output_path)).unwrap();
                        if asm_file != instructions {
                            panic!("ASM comparison failed! FUNCTION: \n{}\nPATH: {}, \n\nOLD: \n{:?}\n\nNEW: \n{:?}\n", file, path.to_str().unwrap(), asm_file, instructions);
                        }
                    }
                    
                    write(format!("{}.ast", output_path), ast).unwrap();
                    write(format!("{}.ir", output_path), ir).unwrap();
                    write(format!("{}.asm", output_path), instructions).unwrap();
                }     
            }
        }
    }
}
#[test]
fn end_to_end_test() {
    use std::process::Command;
    use crate::compiler::compile;
    use std::fs::write;

    fn run_executable(source_name: &str, args: &[&str], expected: &str) {
        match compile(&format!("./executable_test/{}.dl", source_name)) {
            Ok(c) => {
                let output_path = format!("./executable_test/{}.exe", source_name);
                write(output_path, c).unwrap();

                let output = Command::new(format!("./executable_test/{}.exe", source_name)).args(args).output().unwrap();

                if output.status.code().unwrap_or(1) != 0 {
                    panic!("RUNTIME ERROR: {}", String::from_utf8_lossy(&output.stdout).into_owned() + "\n" + &String::from_utf8_lossy(&output.stderr).into_owned());
                }
                assert_eq!(String::from_utf8_lossy(&output.stdout).into_owned(), expected, "Path: {}", format!("./executable_test/{}.dl", source_name));
            },
            Err(e) => panic!("COMPILE ERROR! Path: {}, Error: {e}", format!("./executable_test/{}.dl", source_name)),
        }
    }

    run_executable("factorial", &["6"], "720\n");
    run_executable("factorial", &["5"], "120\n");
    run_executable("factorial", &["2"], "2\n");

    run_executable("loops", &[], "2\n3\n5\n7\n11\n13\n17\n19\n23\n");

    run_executable("primes", &[], 
        "2\n3\n5\n7\n11\n13\n17\n19\n23\n29\n31\n37\n41\n43\n47\n53\n59\n61\n67\n71\n73\n79\n83\n89\n97\n"
    );

    run_executable("structs", &[], 
        "-4\n-13\n44\n12\n-99\n64\n9\n1\n6\n-32\n0\n1\n0\n613\n"
    );
}
