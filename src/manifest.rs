//! Reads content.xml, which describes a mod

use std::fs;
use std::path::Path;

/// The id of the mod in this folder. It is safe as the name of a folder.
pub fn id(folder: &Path) -> Result<String, String> {
    let manifest = folder.join("content.xml");
    let text = fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    let id = mod_id(&text).ok_or_else(|| format!("{}: there is no id", manifest.display()))?;
    if !is_folder_name(&id) {
        return Err(format!("{}: the id \"{id}\" cannot be the name of a folder", manifest.display()));
    }
    Ok(id)
}

/// The attribute id of the element content
fn mod_id(xml: &str) -> Option<String> {
    let tag = &xml[xml.find("<content ")?..];
    let tag = &tag[..tag.find('>')?];
    let value = &tag[tag.find(" id=\"")? + 5..];
    Some(value[..value.find('"')?].to_string())
}

/// On Linux and on Windows, and nothing outside of the output folder. An id can contain spaces. & starts an XML entity.
fn is_folder_name(id: &str) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| c == ' ' || c == '.');
    !edge(id.chars().next()) && !edge(id.chars().last()) && !id.chars().any(|c| c.is_control() || "/\\:*?\"<>|&".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert_eq!(mod_id("<?xml?>\n<content id=\"lm_home\" version=\"100\">").as_deref(), Some("lm_home"));
        assert_eq!(mod_id("<content version=\"1\">\n<dependency id=\"x\"/>"), None);
        assert_eq!(mod_id("<content id=\"SW Interworlds\" version=\"091\">").as_deref(), Some("SW Interworlds"));
    }

    #[test]
    fn folder_names() {
        for id in ["lm_home", "SW Interworlds", "a-b.c", "ä"] {
            assert!(is_folder_name(id), "{id}");
        }
        for id in ["", " ", "..", "../x", "a/b", "a\\b", "C:x", " a", "a ", "a.", "a?b", "a\nb", "a &amp; b"] {
            assert!(!is_folder_name(id), "{id:?}");
        }
    }
}
