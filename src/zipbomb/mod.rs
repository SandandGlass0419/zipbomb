pub mod actions;
pub mod path;

use std::io;
use std::fs::File;
use std::path::{Path, PathBuf};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use path::zip as path_zip;
use path::os as path_os;

pub struct ZipBomb {
    pub path: PathBuf,
    pub writer: Option<ZipWriter<File>>
}

impl ZipBomb {
    pub fn new<P>(path: &P) -> ZipBomb
    where P: AsRef<Path> {
        ZipBomb {
            path: path.as_ref().to_path_buf(),
            writer: None
        }
    }

    pub fn start(&mut self) {
        self.writer = Some(ZipWriter::new())
    }

    pub fn finish_zip(self) -> io::Result<PathBuf> {
        self.writer.finish()?;

        Ok(self.path)
    }

    pub fn abort_zip(self) -> io::Result<PathBuf> {
        self.writer.finish()?;

        std::fs::remove_file(&self.path)?;

        Ok(self.path)
    }
}

#[cfg(test)]
mod zipbomb_test {
    use super::*;
    
    #[test]
    fn new() {
        let bomb = ZipBomb::new(&Path::new("foo.zip")).unwrap();
        assert_eq!("foo.zip", bomb.path.to_str().unwrap());
    }
    
    #[test]
    fn new_safe() {
        let bomb1 = ZipBomb::new_safe(None).unwrap();
        assert_eq!("zipbomb.zip.temp", bomb1.path.to_str().unwrap());

        let bomb2 = ZipBomb::new_safe(Some(&Path::new("./al_merquades/"))).unwrap();
        assert_eq!("./al_merquades/", bomb2.path.to_str().unwrap());
    }
}

pub struct BomberOptions {
    zip_options: SimpleFileOptions,
    count: u32,
    naming: path::Naming,
    root: String,
}