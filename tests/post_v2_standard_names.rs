//! Regression test: a `post` 2.0 table whose glyph names are all standard
//! Macintosh names has an empty string-data block. A font like that, with no
//! composite glyphs, used to fail with
//! "field must be present for version 2.0 (Post.string_data)".

use skrifa::raw::{FontRef, TableProvider};
use tilvisan::{autohint, Args};

#[test]
fn post_v2_with_only_standard_names_can_be_hinted() {
    let args = Args {
        input: "resources/test/post_v2_standard_names.ttf".to_string(),
        composites: true,
        ..Args::default()
    };
    let output = autohint(&args).unwrap_or_else(|e| panic!("autohint failed: {e}"));

    let font = FontRef::new(&output).expect("output is a valid font");
    let post = font.post().expect("output has a post table");
    assert_eq!(post.version().to_major_minor(), (2, 0));
}
