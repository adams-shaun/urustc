// An input `&'a &str` says that the text outlives `'a`, a lifetime around the
// closure. So the text can be returned for `'a`, and stored in a variable
// around the closure whose lifetime `'a` outlives.

struct Pair<'a, 'b, 'text>(&'a &'text str, &'b &'text str);

fn first_word<'a>(line: &'a &str) -> &'a str {
    let word = |line: &'a &str| -> &'a str { line.split(' ').next().unwrap_or("") };
    word(line)
}

fn longest<'a>(lines: &'a [&str]) -> &'a str {
    let mut found: &'a str = "";
    let mut look = |line: &'a &str| {
        if line.len() > found.len() {
            found = *line;
        }
    };
    lines.iter().for_each(&mut look);
    found
}

fn both<'a, 'b: 'a>(left: &mut Vec<&'a str>, right: &mut Vec<&'a str>) {
    let mut keep = |pair: Pair<'a, 'b, '_>| {
        left.push(*pair.0);
        right.push(*pair.1);
    };
    keep(Pair(&"left", &"right"));
}

fn nested<'a>(lines: &'a [&str]) -> Vec<&'a str> {
    let mut all = Vec::new();
    let mut add = |line: &'a &str| {
        let mut inner = || all.push(*line);
        inner();
    };
    add(&lines[0]);
    add(&lines[lines.len() - 1]);
    all
}

fn each<'a, F: for<'text> FnMut(&'a &'text str)>(_owner: &'a mut u8, mut f: F) {
    f(&"given");
}

fn expected() -> String {
    let mut owner = 1;
    let mut seen = "";
    each(&mut owner, |text| seen = *text);
    let seen = seen.to_string();
    owner += 1;
    format!("{seen} {owner}")
}

#[cfg(longer)]
fn longer<'a, 'b>(lines: &'a [&str], first: &'b str) -> &'b str {
    let mut found = first;
    let mut look = |line: &'a &str| found = *line;
    look(&lines[0]);
    found
}

// Both lifetimes that the text outlives have to outlive the variable's.
#[cfg(either)]
fn either<'a, 'b>() -> Vec<&'a str> {
    let mut kept = Vec::new();
    let mut keep = |pair: Pair<'a, 'b, '_>| kept.push(*pair.0);
    keep(Pair(&"left", &"right"));
    kept
}

#[cfg(not_known)]
fn not_known<'a>(lines: &'a [&'a str]) -> Vec<&'a str> {
    let mut all = Vec::new();
    let mut add = |line: &&str| all.push(*line);
    add(&lines[0]);
    all
}

#[cfg(held)]
fn held() {
    let mut owner = 1;
    let mut seen = "";
    each(&mut owner, |text| seen = *text);
    owner += 1;
    println!("{seen} {owner}");
}

fn main() {
    println!("{}", first_word(&"a line"));
    let lines = [
        String::from("one"),
        String::from("three"),
        String::from("two"),
    ];
    let lines: Vec<&str> = lines.iter().map(|line| line.as_str()).collect();
    println!("{}", longest(&lines));
    let (mut left, mut right) = (Vec::new(), Vec::new());
    both(&mut left, &mut right);
    println!("{left:?} {right:?}");
    println!("{:?}", nested(&lines));
    println!("{}", expected());
    #[cfg(longer)]
    longer(&lines, "a");
    #[cfg(either)]
    either();
    #[cfg(not_known)]
    not_known(&lines);
    #[cfg(held)]
    held();
}
