use std::path::Path;

pub enum Naming {
    Uuid,
    Simple,
    Original(String),
}

impl Naming {
    pub fn generate(&self, nth: usize) -> String {
        match self {
            Self::Uuid => Self::new_uuid(),
            Self::Simple => Self::new_simple(nth),
            Self::Original(ori) => Self::new_original(ori, nth),
            _ => Self::new_simple(nth)
        }
    }

    pub fn new_uuid() -> String {
        todo!()
    }

    pub fn new_simple(nth: usize) -> String {
        nth.to_string()
    }

    pub fn new_original(original: &str, nth: usize) -> String {
        format!("{}({})", original, nth)
    }
}

pub mod zip {

}

pub mod os {
    use std::ffi::OsStr;
    use std::path::{Component, PathBuf};

    pub fn is_dir(path: PathBuf) -> Option<&OsStr> {
        
    }

    pub fn add_extension<S>(path: PathBuf, extension: S) -> PathBuf
    where S: AsRef<OsStr> {        
        path.with_added_extension(extension)
    }

    pub fn remove_extension<S>(path: PathBuf, extension: S) -> PathBuf
    where S: AsRef<OsStr> {
        if let Some(ext) = path.extension() && *ext == *extension.as_ref() {
            return path.with_extension("")
        }

        path
    }

    #[test]
    fn add_extension_test() {
        assert_eq!(PathBuf::from("foo.temp"), add_extension(PathBuf::from("foo"), "temp"));
        assert_eq!(PathBuf::from("foo.bar.temp"), add_extension(PathBuf::from("foo.bar"), "temp"));
        assert_eq!(PathBuf::from("/"), add_extension(PathBuf::from("/"), "temp"));
        assert_eq!(PathBuf::from("/a/b/../foo.bar.temp"), add_extension(PathBuf::from("/a/b/../foo.bar"), "temp"));
        assert_eq!(PathBuf::from("./test/"), add_extension(PathBuf::from("./test/"), "ext"));
    }

    #[test]
    fn remove_extension_test() {
        assert_eq!(PathBuf::from("foo"), remove_extension(PathBuf::from("foo.temp"), "temp"));
        assert_eq!(PathBuf::from("foo.bar"), remove_extension(PathBuf::from("foo.bar.temp"), "temp"));
        assert_eq!(PathBuf::from("/"), remove_extension(PathBuf::from("/"), "temp"));
        assert_eq!(PathBuf::from("./a/./../foo.bar"), remove_extension(PathBuf::from("./a/./../foo.bar.temp"), "temp"));

        assert_eq!(PathBuf::from("foo.temp"), remove_extension(PathBuf::from("foo.temp"), "asdf"));
    }
}