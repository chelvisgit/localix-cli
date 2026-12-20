use std::fmt::Write;
use std::path::Path;

use sha2::{Digest, Sha256};

#[test]
fn each_schema_is_the_one_its_source_names() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("schema");
    let source = std::fs::read_to_string(dir.join("SOURCE.md")).unwrap();
    for file in [
        "v1/schema.json",
        "v2/schema.json",
        "v2/schema.unstable.json",
    ] {
        let hash = Sha256::digest(std::fs::read(dir.join(file)).unwrap())
            .iter()
            .fold(String::new(), |mut hex, byte| {
                let _ = write!(hex, "{byte:02x}");
                hex
            });
        assert!(
            source.contains(&format!("| `{file}` | `schema/{file}` | `{hash}` |")),
            "{file} was changed in place, or SOURCE.md names another: {hash}"
        );
    }
}
