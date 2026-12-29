use serde_json::Value;
use std::{
    fs,
    io::{self, ErrorKind, Write},
    path::Path,
};
use tempfile::NamedTempFile;

fn validate(data: &str) -> io::Result<()> {
    let doc: Value = serde_json::from_str(data)?;
    let invalid = || io::Error::new(ErrorKind::InvalidData, "Invalid workbook structure");
    let active = doc["activePageId"].as_str().ok_or_else(invalid)?;
    let pages = doc["pages"].as_array().ok_or_else(invalid)?;
    if !pages.iter().any(|p| p["id"] == active) {
        return Err(invalid());
    }
    for p in pages {
        let h = &p["history"];
        if !p["id"].is_string()
            || !p["name"].is_string()
            || !p["zoom"].is_number()
            || !p["pan"]["x"].is_number()
            || !p["pan"]["y"].is_number()
            || !h["past"].is_array()
            || !h["future"].is_array()
            || !h["present"]["shapes"].is_array()
            || !h["present"]["lines"].is_array()
        {
            return Err(invalid());
        }
    }
    Ok(())
}

pub fn load(dir: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(dir.join("workbook.json")) {
        Ok(data) => {
            validate(&data)?;
            Ok(Some(data))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn replace(dir: &Path, name: &str, data: &str) -> io::Result<()> {
    let mut file = NamedTempFile::new_in(dir)?;
    file.write_all(data.as_bytes())?;
    file.as_file().sync_all()?;
    file.persist(dir.join(name))?;
    Ok(())
}

pub fn save(dir: &Path, data: &str) -> io::Result<()> {
    validate(data)?;
    fs::create_dir_all(dir)?;
    if let Some(old) = load(dir)? {
        if old == data {
            return Ok(());
        }
        replace(dir, "previous.json", &old)?;
    }
    replace(dir, "workbook.json", data)
}

#[cfg(test)]
mod tests {
    use super::*;
    const DOC: &str = r#"{"activePageId":"a","pages":[{"id":"a","name":"Page 1","pan":{"x":0,"y":0},"zoom":1,"history":{"past":[],"future":[],"present":{"shapes":[],"lines":[]}}}]}"#;

    #[test]
    fn round_trip_and_backup() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path();
        assert_eq!(load(dir).unwrap(), None);
        save(dir, DOC).unwrap();
        let edited = DOC.replace("Page 1", "უნივერსიტეტი");
        save(dir, &edited).unwrap();
        assert_eq!(load(dir).unwrap(), Some(edited));
        assert_eq!(fs::read_to_string(dir.join("previous.json")).unwrap(), DOC);
    }

    #[test]
    fn invalid_input_leaves_saved_file_intact() {
        let d = tempfile::tempdir().unwrap();
        save(d.path(), DOC).unwrap();
        for bad in [
            "{}",
            "not JSON",
            &DOC.replace("\"id\":\"a\"", "\"id\":\"b\""),
        ] {
            assert!(save(d.path(), bad).is_err());
        }
        assert_eq!(load(d.path()).unwrap().unwrap(), DOC);
    }

    #[test]
    fn corrupt_file_is_never_silently_replaced() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("workbook.json");
        fs::write(&path, "broken").unwrap();
        assert!(save(d.path(), DOC).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "broken");
    }
}
