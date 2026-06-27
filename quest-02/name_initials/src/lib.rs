pub fn initials(names: Vec<&str>) -> Vec<String> {
    names.into_iter().map(|name| {
       let mut s = String::new();
       for (i , w) in name.split_whitespace().enumerate(){
            if i > 0 {s.push(' ');}
            s.push(w.chars().next().unwrap());
            s.push('.');
       }
       s
    }).collect()
}



