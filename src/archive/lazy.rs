use std::path::PathBuf;

/// A file opened on first read, since a block can hold more files than the process has handles.
pub(super) struct LazyFile {
    path: PathBuf,
    file: Option<std::fs::File>,
    done: bool,
}

impl LazyFile {
    pub(super) fn new(path: PathBuf) -> Self {
        Self {
            path,
            file: None,
            done: false,
        }
    }
}

impl std::io::Read for LazyFile {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.done {
            return Ok(0);
        }

        let file = match &mut self.file {
            Some(file) => file,
            none => none.insert(std::fs::File::open(&self.path)?),
        };

        let read = file.read(buf)?;
        if read == 0 {
            self.done = true;
            self.file = None;
        }
        Ok(read)
    }
}
