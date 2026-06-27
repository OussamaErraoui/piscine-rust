pub fn delete_and_backspace(s: &mut String) {
    let s_copy = s.clone();
    s.clear();

    let mut sn = 0;
    for v in s_copy.chars() {
        if v == '-' {
            s.pop();
        } else if v == '+' { sn += 1; } else if sn > 0 {
            sn -= 1;
        } else {
            s.push(v);
        }
    }
}


pub fn do_operations(v: &mut [String]) {
    for e in v.iter_mut() {
        let op = if e.contains('+') { '+' } else { '-' };

        let parts: Vec<&str> = e.split(op).collect();

        let l: i32 = parts[0].parse().unwrap();
        let r: i32 = parts[1].parse().unwrap();

        let res = if op == '+' { l + r } else { l - r };

        *e = res.to_string();
    }
}



// pub fn do_operations(v: &mut [String]) {
//     v.iter_mut().for_each(|e|{
//         let (l , r) = e.split_once(['+','-']).unwrap();
//         let (l, r) = (l.parse::<i32>().unwrap(), r.parse::<i32>().unwrap());
//         let res = if e.contains('+') { l + r } else { l - r };
//         *e = res.to_string();
//     });
// }