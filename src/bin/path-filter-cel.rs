use std::io;
use std::io::{BufRead, Write};

use cel::{Context, Program, Value};
use clap::Parser;
use rs_path_filter_cel::PathInfo;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The CEL expression to filter paths
    #[arg(long)]
    expr: String,

    /// The name of the variable for the path in the CEL expression
    #[arg(long, default_value = "path")]
    name: String,
}

fn main() {
    let cli = Cli::parse();
    let stdin = io::stdin();
    let mut stdin_lock = stdin.lock();
    let stdout = io::stdout();
    let mut stdout_lock = stdout.lock();

    if let Err(e) = run(cli, &mut stdin_lock, &mut stdout_lock) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run<R: BufRead, W: Write>(cli: Cli, reader: &mut R, writer: &mut W) -> Result<(), io::Error> {
    let program = compile_cel_program(&cli.expr)?;

    let mut ctx = Context::default();
    let mut buffer = String::new();

    while reader.read_line(&mut buffer)? > 0 {
        let path_str = buffer.trim_end();

        let path_info = PathInfo::from(path_str);
        let path_cel_value: cel::Value = path_info.into();

        ctx.add_variable(&cli.name, path_cel_value).map_err(|e| {
            io::Error::other(format!("Error adding variable to CEL context: {}", e))
        })?;

        // Execute the program
        let result_value = program
            .execute(&ctx)
            .map_err(|e| io::Error::other(format!("CEL execution error: {}", e)))?;

        // Check the boolean result
        if let Value::Bool(b) = result_value {
            if b {
                // Manually add the newline because trim_end removed it
                writeln!(writer, "{}", path_str)?;
            }
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "CEL expression did not return a boolean result.",
            ));
        }
        buffer.clear();
    }

    Ok(())
}

fn compile_cel_program(expr: &str) -> Result<Program, io::Error> {
    Program::compile(expr).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("CEL compilation error: {}", e),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    #[test]
    fn test_compile_invalid_cel_expr() {
        let expr = "path.ext ==";
        let result = compile_cel_program(expr);
        assert!(result.is_err());
        assert_eq!(result.err().unwrap().kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn test_run_in_memory() {
        let cli = Cli {
            expr: "path.ext == \"txt\"".to_string(),
            name: "path".to_string(),
        };

        let input = b"file1.txt\nfile2.csv\nfile3.txt\n";
        let mut reader = BufReader::new(input as &[u8]);
        let mut output = Vec::new();

        let result = run(cli, &mut reader, &mut output);
        assert!(result.is_ok());

        let expected_output = b"file1.txt\nfile3.txt\n";
        assert_eq!(output, expected_output);
    }
}
