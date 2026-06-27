pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let v = c as f64;
    (c, v.exp(), v.abs().ln())
}

pub fn str_function(a: String) -> (String, String) {
    let v = a
    .split_whitespace()
    .map(|x| {
        let n : f64 = x.parse().unwrap();
        n.exp().to_string()
    }).collect::<Vec<_>>().join(" ");

    (a, v)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let l = b
    .iter()
    .map( |x| (*x as f64).abs().ln() ).collect();
    (b , l)
}