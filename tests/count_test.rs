use tallyrs::{count, Counts};

const HARBOUR: &str = include_str!("fixtures/harbour.txt");

#[test]
fn empty_text_counts_nothing() {
    assert_eq!(count(""), Counts::default());
}

#[test]
fn counts_words_across_whitespace() {
    assert_eq!(count("one  two\tthree\n").words, 3);
}

#[test]
fn chars_and_bytes_differ_for_accents() {
    let c = count("café");
    assert_eq!((c.chars, c.bytes), (4, 5));
}

#[test]
fn harbour_fixture_matches_wc() {
    // Expected values come from `wc` on the committed file (LF line endings).
    let c = count(HARBOUR);
    assert_eq!(
        c,
        Counts {
            lines: 3,
            words: 15,
            chars: 75,
            bytes: 76
        }
    );
}
