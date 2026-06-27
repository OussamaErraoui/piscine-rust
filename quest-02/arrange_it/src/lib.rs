pub fn arrange_phrase(s: &str) -> String {
    let mut v : Vec<_> = s.split_whitespace().collect();

    v.sort_by_key(|w| w.chars().find(|c| c.is_ascii_digit()).unwrap());
    v.into_iter()
        .map(|w| w.chars().filter(|c| !c.is_ascii_digit()).collect::<String>())
        .collect::<Vec<_>>().join(" ")
}