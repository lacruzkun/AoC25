fn main() {
    let input = std::fs::read_to_string("src/data.txt").unwrap();
    let result: Vec<_> = input.lines().next().unwrap().split(',').collect();
    println!("{:?}", result);
    let mut count = 0;
    for i in result {
        let temp: Vec<_> = i.split('-').map(|x| x.parse::<i64>().unwrap()).collect();
        // println!("{:?}", temp);
        let first = temp[0];
        let second = temp[1];
        for j in first..=second {
            let s = j.to_string();
            let t = vec![];
            let mut t = t.as_slice();

            for i in 0..s.len() {
                let s_copy = s.clone();
                let mut s_copy = s_copy.as_bytes();
                t = &s_copy[0..i + 1];

                if i + 1 < s.len() {
                    while !s_copy.is_empty() {
                        match s_copy.strip_prefix(t) {
                            Some(x) => s_copy = x,
                            None => break,
                        };
                    }
                }

                if s_copy.is_empty() {
                    println!("{j}");
                    count += j;
                    break;
                }
            }
        }
    }
    println!("{count}");
    // println!("{:?}", result);
}
