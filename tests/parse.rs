use std::io::Cursor;

use cdli_atf_parser::{parse_atf, ParseStats};

const SAMPLE: &str = "\
&P100001 = Sample tablet
#atf: lang sux
@obverse
1. 1(disz) sila4
#tr.en: 1 litre
2. mu-[DU]
#tr.en: Delivery
$ blank
&P100002 = Second tablet
@obverse
1. szu ba-ti
";

#[test]
fn parses_monolingual_lines_and_parallel_pairs() {
    let mut mono = Vec::new();
    let mut parallel = Vec::new();

    let stats = parse_atf(Cursor::new(SAMPLE), &mut mono, &mut parallel).unwrap();

    assert_eq!(
        stats,
        ParseStats {
            monolingual_lines: 3,
            parallel_pairs: 2,
        }
    );
    assert_eq!(
        String::from_utf8(mono).unwrap(),
        "1(disz) sila4\nmu-DU\nszu ba-ti\n"
    );
    assert_eq!(
        String::from_utf8(parallel).unwrap(),
        "1(disz) sila4\t1 litre\nmu-DU\tDelivery\n"
    );
}

#[test]
fn ignores_translations_without_a_pending_transliteration() {
    let input = "&P100001 = Sample\n#tr.en: orphan translation\n";
    let mut mono = Vec::new();
    let mut parallel = Vec::new();

    let stats = parse_atf(Cursor::new(input), &mut mono, &mut parallel).unwrap();

    assert_eq!(stats, ParseStats::default());
    assert!(mono.is_empty());
    assert!(parallel.is_empty());
}
