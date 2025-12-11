#[derive(Debug)]
struct Entry {
    pattern: Vec<bool>, // now bools instead of chars
    groups: Vec<Vec<i32>>,
    values: Vec<i32>,
}

fn parse_line(line: &str) -> Entry {
    use regex::Regex;

    // Extract pattern inside [...]
    let pattern_re = Regex::new(r"\[([.#]+)\]").unwrap();
    let pattern_caps = pattern_re.captures(line).expect("pattern [] missing");
    let pattern_str = pattern_caps.get(1).unwrap().as_str();

    let pattern: Vec<bool> = pattern_str
        .chars()
        .map(|c| match c {
            '.' => false,
            '#' => true,
            _ => panic!("invalid character in pattern"),
        })
        .collect();

    // Extract (...) groups
    let groups_re = Regex::new(r"\(([^)]*)\)").unwrap();
    let groups: Vec<Vec<i32>> = groups_re
        .captures_iter(line)
        .map(|cap| {
            cap[1]
                .split(',')
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.trim().parse::<i32>().unwrap())
                .collect()
        })
        .collect();

    // Extract {...} values
    let values_re = Regex::new(r"\{([^}]*)\}").unwrap();
    let values_caps = values_re.captures(line).expect("{values} missing");
    let values_str = values_caps.get(1).unwrap().as_str();

    let values: Vec<i32> = values_str
        .split(',')
        .map(|s| s.trim().parse::<i32>().unwrap())
        .collect();

    Entry {
        pattern,
        groups,
        values,
    }
}

fn parse_text(input: &str) -> Vec<Entry> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(parse_line)
        .collect()
}

fn main() {
    let f = std::fs::read_to_string("src/data.txt").unwrap();
    let entry = parse_text(&f);

    toogle_light(entry)

    println!("{:#?}", entry);
}

fn toogle_light(e: Vec<Entry>) {
    for items in e {
        let mut light = items.pattern.clone();
        for i in 0..light.len() {
            light[i] = false;
        }

        let mut on_position = vec![];

        for i in 0..items.pattern.len() {
            if items.pattern[i] == true{
            on_position.push(i)
            }
        }
        while light != items.pattern {
            apply_trans(button_no, &mut light);

        }

    }

}

fn apply_trans(button_no: i32, light: &mut Vec<bool>) {

}
