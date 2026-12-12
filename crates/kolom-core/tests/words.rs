use kolom_core::{Paths, Session};

// First suggestion for each word, from riti at the pinned commit, emoji off.
const WORDS: &[(&str, &str)] = &[
    ("ami", "আমি"),
    ("tumi", "তুমি"),
    ("apni", "আপনি"),
    ("amra", "আমরা"),
    ("tomra", "তমরা"),
    ("se", "সে"),
    ("tara", "তারা"),
    ("ki", "কি"),
    ("keno", "কেন"),
    ("kothay", "কথায়"),
    ("kokhon", "কখন"),
    ("kemon", "কেমন"),
    ("bhalo", "ভাল"),
    ("kharap", "খারাপ"),
    ("boi", "বই"),
    ("pani", "পানি"),
    ("bhat", "ভাত"),
    ("ghor", "ঘর"),
    ("bari", "বারি"),
    ("desh", "দেশ"),
    ("manush", "মানুষ"),
    ("shomoy", "শময়"),
    ("din", "দিন"),
    ("rat", "রাত"),
    ("shokal", "শোকাল"),
    ("bikal", "বিকাল"),
    ("shondha", "সন্ধ্যা"),
    ("bondhu", "বন্ধু"),
    ("poribar", "পরিবার"),
    ("school", "স্কুল"),
    ("kaj", "কাজ"),
    ("taka", "তাকা"),
    ("bajar", "বাজার"),
    ("kotha", "কথা"),
    ("bhasha", "ভাষা"),
    ("bangla", "বাংলা"),
    ("ekhon", "এখন"),
    ("pore", "পরে"),
    ("age", "আগে"),
    ("ajke", "আজকে"),
    ("kal", "কাল"),
    ("golpo", "গল্প"),
    ("gan", "গান"),
    ("chobi", "ছবি"),
    ("shundor", "সুন্দর"),
    ("boro", "বড়ো"),
    ("choto", "ছট"),
    ("notun", "নতুন"),
    ("purano", "পুরাণ"),
    ("sotti", "সত্যি"),
    ("obosshoi", "অবশই"),
    ("dhonnobad", "ধন্যবাদ"),
];

#[test]
fn common_words_keep_their_first_suggestion() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = Session::new(Paths::under(dir.path()));
    let mut wrong = Vec::new();
    for (typed, expected) in WORDS {
        for c in typed.chars() {
            s.key(c, s.view().selected);
        }
        let got = s.view().candidates[s.view().selected].clone();
        if got != *expected {
            wrong.push(format!("{typed}: expected {expected}, got {got}"));
        }
        s.reset();
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
