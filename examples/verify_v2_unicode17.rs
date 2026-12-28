//! Synthetic Unicode conformance and frozen historical V2 compatibility gate.
//! Stdout is consumed by SHA-256 in CI; never pass user text to this probe.

use std::io::{BufWriter, Write};

use teloxide_antispam::preprocess::{char_tokens, prepare_text, word_tokens};
use unicode_normalization::{UNICODE_VERSION, UnicodeNormalization};

fn parse_text(column: &str) -> String {
    column
        .split_whitespace()
        .map(|code| char::from_u32(u32::from_str_radix(code, 16).unwrap()).unwrap())
        .collect()
}

fn unassigned_in_unicode17() -> Vec<(u32, u32)> {
    let ranges: Vec<_> = include_str!("../test-data/unicode/17.0.0/unassigned-ranges.tsv")
        .lines()
        .skip(1)
        .map(|line| {
            let (start, end) = line.split_once('\t').unwrap();
            (
                u32::from_str_radix(start, 16).unwrap(),
                u32::from_str_radix(end, 16).unwrap(),
            )
        })
        .collect();
    assert!(ranges.iter().all(|(start, end)| start <= end));
    assert!(ranges.windows(2).all(|pair| pair[0].1 < pair[1].0));
    ranges
}

fn previously_assigned(input: &str, unassigned: &[(u32, u32)]) -> bool {
    input.chars().all(|scalar| {
        let scalar = u32::from(scalar);
        let at = unassigned.partition_point(|(_, end)| *end < scalar);
        unassigned.get(at).is_none_or(|(start, _)| scalar < *start)
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(UNICODE_VERSION, (18, 0, 0));
    let unassigned = unassigned_in_unicode17();
    // Independent source: pinned Unicode 18 NormalizationTest; its input set
    // includes all unique Unicode 17 conformance inputs. The official Unicode
    // 17 general-category table selects the historical assigned profile.
    let corpus = include_str!("../test-data/unicode/18.0.0/NormalizationTest.txt");
    let stdout = std::io::stdout();
    let mut output = BufWriter::new(stdout.lock());
    let mut checked = 0;
    let mut historical = 0;
    for line in corpus.lines() {
        let columns: Vec<_> = line.split('#').next().unwrap().split(';').collect();
        if columns.len() < 5 {
            continue;
        }
        let expected = parse_text(columns[3]);
        for column in &columns[..5] {
            let input = parse_text(column);
            // UAX #15 conformance: NFKC(c1..c5) == c4. This is a normative
            // oracle, not a result captured from the previous library.
            assert_eq!(input.nfkc().collect::<String>(), expected);
            checked += 1;
            if !previously_assigned(&input, &unassigned) {
                continue;
            }

            // Freeze the V2 observable view on independently selected
            // historical inputs: prepared text, flags, and actual model
            // feature strings. CI compares the stream to a separately
            // recorded old-version digest, rather than recalculating it
            // from the candidate. This is compatibility, not correctness.
            let prepared = prepare_text(&input);
            let model_text = prepared.model_text();
            let words = word_tokens(&model_text);
            let chars = char_tokens(&model_text);
            serde_json::to_writer(&mut output, &(prepared, words, chars))?;
            writeln!(output)?;
            historical += 1;
        }
    }
    output.flush()?;
    assert_eq!(checked, 100_855);
    assert_eq!(historical, 100_295);
    Ok(())
}
