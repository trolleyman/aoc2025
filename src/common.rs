use anyhow::{Context, Result};
use std::{
    fs::File,
    io::{BufRead, BufReader, Lines},
    path::{Path, PathBuf},
};

/// Get the `input/` for the challenges.
pub fn get_input_dir() -> PathBuf {
    format!("{}/input", env!("CARGO_MANIFEST_DIR")).into()
}

pub fn load_file<P: AsRef<Path>>(path: P) -> Result<File> {
    let path = path.as_ref();
    let path = if path.is_relative() {
        get_input_dir().join(path)
    } else {
        path.to_path_buf()
    };
    File::open(&path).with_context(|| format!("Failed to open file: {}", path.display()))
}

pub fn load_lines<P: AsRef<Path>>(path: P) -> Result<impl Iterator<Item = Result<String>>> {
    struct LineIterator {
        lines: Lines<BufReader<File>>,
        path: PathBuf,
        line: usize,
    }

    impl Iterator for LineIterator {
        type Item = Result<String>;

        fn next(&mut self) -> Option<Self::Item> {
            self.line += 1;
            match self.lines.next() {
                Some(Ok(s)) => Some(Ok(s)),
                Some(Err(e)) => Some(Err(e).with_context(|| {
                    format!(
                        "IO error reading line {} from file {}",
                        self.line,
                        self.path.display()
                    )
                })),
                None => None,
            }
        }
    }

    let path = path.as_ref();
    Ok(LineIterator {
        lines: BufReader::new(load_file(path)?).lines(),
        path: path.to_path_buf(),
        line: 1,
    })
}

pub fn load_lines_nonempty<P: AsRef<Path>>(
    path: P,
) -> Result<impl Iterator<Item = Result<String>>> {
    Ok(load_lines(path)?.into_iter().filter(|result| match result {
        Ok(s) => s.len() != 0,
        Err(_) => true,
    }))
}
