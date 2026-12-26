use std::{borrow::Cow, hint::black_box};

use honggfuzz::fuzz;
use java_string::JavaStr;

fn main() {
    loop {
        fuzz(|data| {
            if let Ok(s) = JavaStr::from_semi_utf8(data) {
                assert_eq!(s.as_bytes(), data);

                let _ = black_box(s.as_str());
                let _ = black_box(s.to_modified_utf8());
            } else if let Ok(s) = JavaStr::from_modified_utf8(data) {
                if matches!(s, Cow::Borrowed(_)) {
                    assert_eq!(s.as_bytes(), data);
                } else {
                    assert!(data.len() > s.len());
                }

                let _ = black_box(s.as_str());
                assert_eq!(s.to_modified_utf8(), data);
            }
        });
    }
}
