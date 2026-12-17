//! Only numbers and fixed strings enter the query. Nothing reads a save,
//! uploads a file or submits a report. GitHub opens a draft in the browser.
use super::Camera;

fn encode(s: &str) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            write!(out, "%{b:02X}").unwrap();
        }
    }
    out
}

fn url(c: Camera, seed: u64, generator: u32, layout: usize, suggestion: bool) -> String {
    let title = if suggestion { "Feedback" } else { "Bug" };
    let prompt = if suggestion {
        "### What I noticed\n\n\n### What I would change and why\n\n"
    } else {
        "### What went wrong\n\n\n### How to reproduce it\n1. \n\n### What I expected\n\n"
    };
    let mode = if c.motion.foot {
        "land"
    } else if c.float {
        "surface"
    } else {
        "underwater"
    };
    let scheme = ["Console 1", "Console 2", "Classic"]
        .get(layout)
        .unwrap_or(&"unknown");
    let body = format!(
        "{prompt}\n### Game location\nShoals {} | seed {seed} | generator {generator} | {mode}\n\
         Camera XYZ ({:.2}, {:.2}, {:.2}) | yaw {:.3} | pitch {:.3} radians\n\
         Controller preset {scheme}\n\nOptional: drag a screenshot here. This issue will be public. Remove personal details before submitting.",
         env!("CARGO_PKG_VERSION"), c.eye.x, c.eye.y, c.eye.z, c.yaw, c.pitch
    );
    format!("https://github.com/themightyikari/moonveil-shoals/issues/new?template=bug.md&title=%5B{title}%5D%20&body={}",encode(&body))
}

#[cfg(windows)]
pub(super) fn open(c: Camera, seed: u64, generator: u32, layout: usize, suggestion: bool) -> bool {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let target: Vec<u16> = url(c, seed, generator, layout, suggestion)
        .encode_utf16()
        .chain([0])
        .collect();
    unsafe {
        ShellExecuteW(
            null_mut(),
            null(),
            target.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        ) as isize
            > 32
    }
}
#[cfg(not(windows))]
pub(super) fn open(_: Camera, _: u64, _: u32, _: usize, _: bool) -> bool {
    false
}

#[test]
fn reports_are_unsent_public_drafts_with_only_game_context() {
    let mut c = Camera::new();
    c.eye.x = -0.645;
    for suggestion in [true, false] {
        let link = url(c, 693417, 12, 2, suggestion);
        assert!(link
            .starts_with("https://github.com/themightyikari/moonveil-shoals/issues/new?"));
        assert!(link.contains("seed%20693417") && link.contains("Classic"));
        assert!(link.contains(env!("CARGO_PKG_VERSION")));
        assert_eq!(link.contains("reproduce"), !suggestion);
        assert_eq!(link.matches('&').count(), 2);
        assert!(!link.contains('\\') && !link.contains(' ') && link.len() < 1600);
    }
    assert_eq!(encode("a&? +#\n"), "a%26%3F%20%2B%23%0A");
}
