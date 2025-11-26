use cel::Value;
use cel::objects::{Key, Map};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

pub struct PathInfo {
    full_path: PathBuf,
}

impl From<&str> for PathInfo {
    fn from(s: &str) -> Self {
        let path = PathBuf::from(s);
        PathInfo { full_path: path }
    }
}

impl From<PathInfo> for Value {
    fn from(path_info: PathInfo) -> Self {
        let mut map = Map {
            map: Arc::new(HashMap::new()),
        };

        let path = &path_info.full_path;

        if let Some(internal_map) = Arc::get_mut(&mut map.map) {
            let ext = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_string();
            internal_map.insert(
                Key::String(Arc::new("ext".to_string())),
                Value::String(ext.into()),
            );

            if let Some(file_name) = path.file_name().and_then(|os_str| os_str.to_str()) {
                internal_map.insert(
                    Key::String(Arc::new("basename".to_string())),
                    Value::String(file_name.to_string().into()),
                );
            }
            if let Some(parent) = path.parent().and_then(|p| p.to_str()) {
                internal_map.insert(
                    Key::String(Arc::new("parent".to_string())),
                    Value::String(parent.to_string().into()),
                );
            }
            if let Some(file_stem) = path.file_stem().and_then(|os_str| os_str.to_str()) {
                internal_map.insert(
                    Key::String(Arc::new("file_stem".to_string())),
                    Value::String(file_stem.to_string().into()),
                );
            }
        }

        Value::Map(map)
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn test_path_info_from_str() {
        let path_str = "dir1/dir2/file.txt";
        let path_info = PathInfo::from(path_str);
        assert_eq!(path_info.full_path, PathBuf::from(path_str));

        let cel_value: Value = path_info.into();
        if let Value::Map(map) = cel_value {
            // Access internal map for assertions
            let internal_map = map.map.as_ref();
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("ext".to_string()))),
                Some(&Value::String("txt".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("basename".to_string()))),
                Some(&Value::String("file.txt".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("parent".to_string()))),
                Some(&Value::String("dir1/dir2".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("file_stem".to_string()))),
                Some(&Value::String("file".to_string().into()))
            );
        } else {
            panic!("Expected a CEL Map Value");
        }
    }

    #[test]
    fn test_path_info_root_path() {
        let path_str = "/root/file.ext";
        let path_info = PathInfo::from(path_str);
        let cel_value: Value = path_info.into();
        if let Value::Map(map) = cel_value {
            let internal_map = map.map.as_ref();
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("ext".to_string()))),
                Some(&Value::String("ext".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("basename".to_string()))),
                Some(&Value::String("file.ext".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("parent".to_string()))),
                Some(&Value::String("/root".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("file_stem".to_string()))),
                Some(&Value::String("file".to_string().into()))
            );
        } else {
            panic!("Expected a CEL Map Value");
        }
    }

    #[test]
    fn test_path_info_no_extension() {
        let path_str = "dir/filename_no_ext";
        let path_info = PathInfo::from(path_str);
        let cel_value: Value = path_info.into();
        if let Value::Map(map) = cel_value {
            let internal_map = map.map.as_ref();
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("ext".to_string()))),
                Some(&Value::String("".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("basename".to_string()))),
                Some(&Value::String("filename_no_ext".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("parent".to_string()))),
                Some(&Value::String("dir".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("file_stem".to_string()))),
                Some(&Value::String("filename_no_ext".to_string().into()))
            );
        } else {
            panic!("Expected a CEL Map Value");
        }
    }

    #[test]
    fn test_path_info_only_filename() {
        let path_str = "file.csv";
        let path_info = PathInfo::from(path_str);
        let cel_value: Value = path_info.into();
        if let Value::Map(map) = cel_value {
            let internal_map = map.map.as_ref();
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("ext".to_string()))),
                Some(&Value::String("csv".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("basename".to_string()))),
                Some(&Value::String("file.csv".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("parent".to_string()))),
                Some(&Value::String("".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("file_stem".to_string()))),
                Some(&Value::String("file".to_string().into()))
            );
        } else {
            panic!("Expected a CEL Map Value");
        }
    }

    #[test]
    fn test_path_info_dotfile() {
        let path_str = ".config";
        let path_info = PathInfo::from(path_str);
        let cel_value: Value = path_info.into();
        if let Value::Map(map) = cel_value {
            let internal_map = map.map.as_ref();
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("ext".to_string()))),
                Some(&Value::String("".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("basename".to_string()))),
                Some(&Value::String(".config".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("parent".to_string()))),
                Some(&Value::String("".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("file_stem".to_string()))),
                Some(&Value::String(".config".to_string().into()))
            );
        } else {
            panic!("Expected a CEL Map Value");
        }
    }

    #[test]
    fn test_path_info_multiple_dots() {
        let path_str = "archive.tar.gz";
        let path_info = PathInfo::from(path_str);
        let cel_value: Value = path_info.into();
        if let Value::Map(map) = cel_value {
            let internal_map = map.map.as_ref();
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("ext".to_string()))),
                Some(&Value::String("gz".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("basename".to_string()))),
                Some(&Value::String("archive.tar.gz".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("parent".to_string()))),
                Some(&Value::String("".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("file_stem".to_string()))),
                Some(&Value::String("archive.tar".to_string().into()))
            );
        } else {
            panic!("Expected a CEL Map Value");
        }
    }

    #[test]
    fn test_path_info_trailing_slash() {
        let path_str = "my/dir/";
        let path_info = PathInfo::from(path_str);
        let cel_value: Value = path_info.into();
        if let Value::Map(map) = cel_value {
            let internal_map = map.map.as_ref();
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("ext".to_string()))),
                Some(&Value::String("".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("basename".to_string()))),
                Some(&Value::String("dir".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("parent".to_string()))),
                Some(&Value::String("my".to_string().into()))
            );
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("file_stem".to_string()))),
                Some(&Value::String("dir".to_string().into()))
            );
        } else {
            panic!("Expected a CEL Map Value");
        }
    }

    #[test]
    fn test_path_info_empty_path() {
        let path_str = "";
        let path_info = PathInfo::from(path_str);
        let cel_value: Value = path_info.into();
        if let Value::Map(map) = cel_value {
            let internal_map = map.map.as_ref();
            assert_eq!(
                internal_map.get(&Key::String(Arc::new("ext".to_string()))),
                Some(&Value::String("".to_string().into()))
            );
            assert!(!internal_map.contains_key(&Key::String(Arc::new("basename".to_string()))));
            assert!(!internal_map.contains_key(&Key::String(Arc::new("parent".to_string()))));
            assert!(!internal_map.contains_key(&Key::String(Arc::new("file_stem".to_string()))));
        } else {
            panic!("Expected a CEL Map Value");
        }
    }
}
