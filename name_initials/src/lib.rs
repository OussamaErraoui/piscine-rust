pub fn initials(names: Vec<&str>) -> Vec<String> {
    names.iter().map(|name| {
        name.split_whitespace().map(|w|{
            let mut s = String::new();
            s.push(w.chars().next().unwrap());
            s.push('.');
            s
        }).collect::<Vec<_>>().join(" ")
    }).collect()
}



