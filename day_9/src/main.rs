use std::collections::HashMap;
fn main() {
    let input = std::fs::read_to_string("src/data.txt").unwrap();
    let result: Vec<_> = input
        .lines()
        .map(|x| {
            let first: Vec<_> = x.split(',').collect();
            (
                first[0].parse::<i64>().unwrap(),
                first[1].parse::<i64>().unwrap(),
            )
        })
        .collect();

    let mut max_area = 0;
    let mut vdata = result.clone();

    let valid_points = make_bounding_data(&mut vdata);
    let map = build_bounds(&valid_points);

    println!("finished making boudinding data");
    for i in 0..result.len() - 1 {
        for j in i + 1..result.len() {
            let a = result[i];
            let b = result[j];
            let point1 = (a.0, b.1);
            let point2 = (b.0, a.1);
            if is_valid_point(point1, &map) && is_valid_point(point2, &map) {
                let mut v = vec![a, b, point1, point2];
                let temp_bound = make_bounding_data(&mut v);
                let mut f = true;
                for i in temp_bound {
                    if !is_valid_point(i, &map) {
                        f = false;
                        break;
                    }
                }
                if f {
                    let area = get_area(a, b);
                    if area > max_area {
                        max_area = area;
                        println!(" the maximum area is {}", max_area);
                        println!("with points: {:?} and {:?}", a, b);
                    }
                }
            }
        }
    }
}

fn get_area(a: (i64, i64), b: (i64, i64)) -> i64 {
    let temp_max = ((a.0 - b.0).abs() + 1) * ((a.1 - b.1).abs() + 1);
    return temp_max;
}

fn build_bounds(data: &Vec<(i64, i64)>) -> HashMap<i64, (i64, i64, usize)> {
    let mut map: HashMap<i64, (i64, i64, usize)> = HashMap::new();
    for &(x, y) in data {
        map.entry(y)
            .and_modify(|(mi, ma, cnt)| {
                if x < *mi {
                    *mi = x;
                }
                if x > *ma {
                    *ma = x;
                }
                *cnt += 1;
            })
            .or_insert((x, x, 1));
    }
    map
}

fn is_valid_point(p: (i64, i64), bounds: &HashMap<i64, (i64, i64, usize)>) -> bool {
    match bounds.get(&p.1) {
        Some(&(mi, ma, cnt)) if cnt > 1 => mi <= p.0 && p.0 <= ma,
        _ => false,
    }
}

fn make_bounding_data(data: &mut [(i64, i64)]) -> Vec<(i64, i64)> {
    let mut dv: Vec<_> = data.iter().map(|&x| x).collect();
    let mut v = vec![];
    for i in 0..data.len() - 1 {
        for j in i + 1..data.len() {
            let mut temp_v = vec![];
            let a = data[i];
            let b = data[j];
            if a.0 == b.0 {
                if a.1 > b.1 {
                    let mut t = a.1 - 1;
                    while t > b.1 {
                        let p = (a.0, t);
                        temp_v.push(p);
                        t = t - 1;
                    }
                }
                if a.1 < b.1 {
                    let mut t = a.1 + 1;
                    while t < b.1 {
                        let p = (a.0, t);
                        temp_v.push(p);
                        t = t + 1;
                    }
                }
            } else if a.1 == b.1 {
                if a.0 > b.0 {
                    let mut t = a.0 - 1;
                    while t > b.0 {
                        let p = (t, a.1);
                        temp_v.push(p);
                        t = t - 1;
                    }
                }
                if a.0 < b.0 {
                    let mut t = a.0 + 1;
                    while t < b.0 {
                        let p = (t, a.1);
                        temp_v.push(p);
                        t = t + 1;
                    }
                }
            }
            if !temp_v.is_empty() {
                v.append(&mut temp_v);
            }
        }
    }
    v.append(&mut dv);
    v.sort();

    v
}
