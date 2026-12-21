use super::*;
use crate::test_support::Scratch;

/// A 3x2 PNG's first bytes: the signature and the header chunk.
fn png() -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend(3u32.to_be_bytes());
    bytes.extend(2u32.to_be_bytes());
    bytes.extend([8, 6, 0, 0, 0]);
    bytes
}

#[test]
fn a_dropped_path_is_known_however_the_terminal_writes_it() {
    let dir = Scratch::new();
    let picture = dir.path().join("shot\u{202f}one.png");
    std::fs::write(&picture, png()).unwrap();
    let notes = dir.path().join("my notes.txt");
    std::fs::write(&notes, "hi").unwrap();
    let shown = picture.display().to_string();
    assert_eq!(
        resolve(&format!("'{shown}'")),
        Some(Dropped::Image(picture.clone()))
    );
    assert_eq!(resolve(&shown), Some(Dropped::Image(picture)));
    let escaped = notes.display().to_string().replace(' ', "\\ ");
    assert_eq!(resolve(&escaped), Some(Dropped::File(notes.clone())));
    let address = format!("file://{}", notes.display()).replace(' ', "%20");
    assert_eq!(resolve(&address), Some(Dropped::File(notes)));
    assert_eq!(
        resolve(&dir.path().display().to_string()),
        Some(Dropped::File(dir.path().to_path_buf()))
    );
    assert_eq!(resolve("relative/path.png"), None);
    assert_eq!(
        resolve(&dir.path().join("missing.png").display().to_string()),
        None
    );
}

#[test]
fn a_kept_picture_is_a_copy_that_outlives_the_original() {
    let dir = Scratch::new();
    let original = dir.path().join("shot.png");
    std::fs::write(&original, png()).unwrap();
    let kept = keep(&original, &dir.path().join("pasted"));
    std::fs::remove_file(&original).unwrap();
    assert!(kept.is_file() && kept.to_string_lossy().ends_with("-shot.png"));
}

// Linux: the clipboard's picture, taken with the system's tool (wl-paste on Wayland, xclip on
// X11) and kept under a stamp, as macOS takes it with osascript.
#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    /// A 3x2 GIF's bytes: its signature and its size.
    fn gif() -> Vec<u8> {
        b"GIF89a\x03\x00\x02\x00".to_vec()
    }

    /// A tool named `name` in `dir` that runs `script`, its path to hand to the paste.
    fn tool(dir: &Scratch, name: &str, script: &str) -> String {
        let path = dir.path().join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path.display().to_string()
    }

    /// The 3x2 PNG's bytes as one printf argument: the signature, the header chunk, the size.
    const PNG_OCTAL: &str = r"\211PNG\015\012\032\012\000\000\000\015IHDR\000\000\000\003\000\000\000\002\010\006\000\000\000";

    #[test]
    fn the_wayland_clipboard_s_picture_is_pasted() {
        let scratch = Scratch::new();
        let wl_paste = tool(
            &scratch,
            "wl-paste",
            &format!(
                "case \"$1\" in\n  --list-types) printf 'text/plain\\nimage/png\\n' ;;\n  *) printf '{PNG_OCTAL}' ;;\nesac"
            ),
        );
        let path = clipboard_with(scratch.path(), &wl_paste, "no-such-xclip").unwrap();
        assert!(path.is_file() && path.to_string_lossy().ends_with(".png"));
        assert_eq!(std::fs::read(&path).unwrap(), png());
    }

    #[test]
    fn xclip_is_tried_when_wl_paste_holds_no_picture() {
        let scratch = Scratch::new();
        let wl_paste = tool(&scratch, "wl-paste", "exit 1");
        let xclip = tool(
            &scratch,
            "xclip",
            "case \"$*\" in\n  *TARGETS*) printf 'image/gif\\nTARGETS\\nTIMESTAMP\\n' ;;\n  *) printf 'GIF89a\\003\\000\\002\\000' ;;\nesac",
        );
        let path = clipboard_with(scratch.path(), &wl_paste, &xclip).unwrap();
        assert!(path.is_file() && path.to_string_lossy().ends_with(".gif"));
        assert_eq!(std::fs::read(&path).unwrap(), gif());
    }

    #[test]
    fn the_first_picture_the_model_takes_is_chosen() {
        assert_eq!(
            pick_image_type("text/plain\nimage/jpeg;charset=binary\nimage/PNG"),
            Some(("image/png", "png"))
        );
        assert_eq!(
            pick_image_type("image/gif\nimage/webp"),
            Some(("image/webp", "webp"))
        );
        assert_eq!(
            pick_image_type("image/gif;charset=binary"),
            Some(("image/gif", "gif"))
        );
        assert_eq!(pick_image_type("text/plain\nimage/bmp"), None);
        assert_eq!(pick_image_type(""), None);
    }

    #[test]
    fn with_no_picture_the_person_is_told() {
        let scratch = Scratch::new();
        let wl_paste = tool(&scratch, "wl-paste", "printf 'text/plain\\n'");
        let why = clipboard_with(scratch.path(), &wl_paste, "no-such-xclip").unwrap_err();
        assert_eq!(why, "the clipboard holds no picture");
    }
}
