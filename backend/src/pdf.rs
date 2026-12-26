use crate::cv::Cv;
use std::io::{self, Write};
use std::process::{Command, Stdio};

const TEMPLATE: &str = include_str!("../../cv.typ");

#[derive(Debug)]
pub enum CvError {
    Json(serde_json::Error),
    Invalid(&'static str),
    Io(io::Error),
    Compilation(String),
}

/// Parses a complete CV and runs the local Typst compiler synchronously.
pub fn generate_pdf(input: &[u8]) -> Result<Vec<u8>, CvError> {
    let cv: Cv = serde_json::from_slice(input).map_err(CvError::Json)?;
    cv.validate().map_err(CvError::Invalid)?;
    let json = serde_json::to_string(&cv).map_err(CvError::Json)?;
    // Quote the serialised JSON as one string literal, including its escape characters.
    let literal = serde_json::to_string(&json).map_err(CvError::Json)?;
    let template = TEMPLATE
        .trim_end()
        .strip_suffix("#render(json(\"cv.json\"))")
        .ok_or_else(|| CvError::Compilation("missing template entry point".into()))?;
    let source = format!("{template}#render(json(bytes({literal})))");
    compile("typst", &source)
}

fn compile(program: &str, source: &str) -> Result<Vec<u8>, CvError> {
    let mut child = Command::new(program)
        .args([
            "compile",
            "--diagnostic-format",
            "short",
            "--format",
            "pdf",
            "-",
            "-",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(CvError::Io)?;
    // Reap the compiler even if it closes stdin early.
    let write_result = child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(source.as_bytes());
    let output = child.wait_with_output().map_err(CvError::Io)?;
    if !output.status.success() {
        return Err(CvError::Compilation(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    write_result.map_err(CvError::Io)?;
    Ok(output.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_compiler_and_invalid_source_are_distinct() {
        assert!(
            matches!(compile("/missing/typst", "test"), Err(CvError::Io(err)) if err.kind()==io::ErrorKind::NotFound)
        );
        assert!(
            matches!(compile("typst", "#let ="), Err(CvError::Compilation(message)) if message.contains("error"))
        );
    }
}
