//! Turns data/*.tsv.gz into the FSTs kolom-core includes.
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

fn lines(path: &Path) -> Vec<String> {
    println!("cargo:rerun-if-changed={}", path.display());
    let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    BufReader::new(flate2::read::GzDecoder::new(file)).lines().map(|l| l.unwrap()).collect()
}

/// upodesh's key encoding: each Bangla char as its low byte (U+0980..U+09FF -> 0x80..0xFF).
fn key(word: &str) -> Option<Vec<u8>> {
    word.chars().map(|c| ((0x0980..=0x09FF).contains(&(c as u32))).then_some(c as u8)).collect()
}

fn main() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    let mut words: Vec<(Vec<u8>, u64)> = lines(&data.join("words.tsv.gz"))
        .iter()
        .filter_map(|l| {
            let (w, c) = l.split_once('\t')?;
            Some((key(w)?, c.parse().ok()?))
        })
        .collect();
    words.sort();
    words.dedup_by(|a, b| a.0 == b.0);
    let mut b = fst::raw::Builder::memory();
    for (k, v) in words {
        b.insert(k, v).unwrap();
    }
    std::fs::write(out.join("words.fst"), b.into_inner().unwrap()).unwrap();

    let mut pairs: Vec<(String, u64)> = lines(&data.join("pairs.tsv.gz"))
        .iter()
        .filter_map(|l| {
            let mut f = l.split('\t');
            let (a, b, c) = (f.next()?, f.next()?, f.next()?);
            Some((format!("{a}\0{b}"), c.parse().ok()?))
        })
        .collect();
    pairs.sort();
    pairs.dedup_by(|a, b| a.0 == b.0);
    let mut b = fst::MapBuilder::memory();
    for (k, v) in pairs {
        b.insert(k, v).unwrap();
    }
    std::fs::write(out.join("pairs.fst"), b.into_inner().unwrap()).unwrap();

    let english = lines(&data.join("english.tsv.gz")).join("\n");
    std::fs::write(out.join("english.tsv"), english).unwrap();
}
