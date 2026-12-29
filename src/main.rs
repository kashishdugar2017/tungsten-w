fn cut(question: &str, word: &str) -> Option<(String, String)> {
    for (place, _) in question.match_indices(word) {
        let before = &question[..place];
        let after = &question[place + word.len()..];
        if before.matches('"').count() % 2 == 0 {
            return Some((before.to_string(), after.to_string()));
        }
    }
    None
}

#[allow(dead_code)]
fn meaning(question: &str) -> String {
    if let Some ((left, right)) = cut(question, " and ") {
        return format!("({}) && ({})", meaning(&left), meaning(&right));
    }
    if let Some (left) = question.strip_suffix(" sorted") {
        return format!("{}.is_sorted()", left);
    }
    if let Some (left) = question.strip_suffix(" capital") {
        return format!("{}.starts_with(char::is_uppercase)", left);
    }
    if let Some ((left, right)) = cut(question, " not has ") {
        return format!("!{}.contains({})", left, right);
    }
    if let Some ((left, right)) = cut(question, " not ends with ") {
        return format!("!{}.ends_with({})", left, right);
    }
    if let Some ((left, right)) = cut(question, " not starts with ") {
        return format!("!{}.starts_with({})", left, right);
    }
    if let Some ((left, right)) = cut(question, " ends with ") {
        return format!("{}.ends_with({})", left, right);
    }
    if let Some (left) = question.strip_suffix(" is not empty") {
        return format!("!{}.is_empty()", left);
    }
    if let Some ((left, right)) = cut(question, " has ") {
        return format!("{}.contains({})", left, right);
    }
    if let Some ((left, right)) = cut(question, " is in ") {
        return format!("{}.contains(&{})", right, left);
    }
    if let Some ((left, right)) = cut(question, " starts with ") {
        return format!("{}.starts_with({})", left, right);
    }
    if let Some ((left, right)) = cut(question, " not ") {
        return format!("{} != {}", left, right);
    }
    if let Some ((left, right)) = cut(question, " multiple of ") {
        return format!("{} % {} == 0", left, right);
    }
    if let Some ((left, right)) = cut(question, " at least ") {
        return format!("{} >= {}", left, right);
    }
    if let Some ((left, right)) = cut(question, " same as ") {
        return format!("{} == {}", left, right);
    }
    if let Some ((left, right)) = cut(question, " at most ") {
        return format!("{} <= {}", left, right);
    }
    if let Some ((left, right)) = cut(question, " longer than ") {
        return format!("{}.len() > {}", left, right);
    }
    if let Some ((left, right)) = cut(question, " exactly ") {
        return format!("{}.len() == {}", left, right);
    }
    if let Some ((left, right)) = cut(question, " shorter than ") {
        return format!("{}.len() < {}", left, right);
    }
    if let Some (left) = question.strip_suffix(" even") {
        return format!("{} % 2 == 0", left);
    }
    if let Some (left) = question.strip_suffix(" odd") {
        return format!("{} % 2 != 0", left);
    }
    if let Some (left) = question.strip_suffix(" positive") {
        return format!("{} > 0", left);
    }
    if let Some (left) = question.strip_suffix(" negative") {
        return format!("{} < 0", left);
    }
    if let Some (left) = question.strip_suffix(" is empty") {
        return format!("{}.is_empty()", left);
    }
    if let Some ((mid, rest)) = cut(question, " between ") {
        if let Some ((low, high)) = rest.split_once(" ") {
            return format!("{} < {} && {} > {}", low, mid, high, mid);
        }
    }
    question.to_string()
}

#[allow(dead_code)]
fn translate(line: &str, number: usize) -> String {
    let line = line.trim();
    let label = format!("line {}: {}", number, line);
    if line.starts_with("ensures ") {
        let question = line.replacen("ensures ", "", 1);
        format!("ensures({}, {:?});", meaning(&question), label)
    }
    else if line.starts_with("demands ") {
        let question = line.replacen("demands", "", 1);
        format!("demands({}, {:?});", meaning(&question), label)
    }
    else {
        line.to_string()
    }
}

fn main() {
    let file = std::env::args().nth(1).unwrap_or("first.w".to_string());
    let code = std::fs::read_to_string(&file).expect("Can't find the file");
    let mut rust = String::new();
    rust.push_str(include_str!("ensures.rs"));
    rust.push_str("\nfn main() {\n");
    for (number, line) in code.lines().enumerate() {
        rust.push_str(&translate(line, number + 1));
        rust.push('\n');
    }
    rust.push('}');
    std::fs::write("out.rs", rust).expect("can't make file");
    let program = format!("./out{}", std::env::consts::EXE_SUFFIX);
    let result = std::process::Command::new("rustc").arg("out.rs").status().expect("Can't find Rust");
    if result.success() {
        std::process::Command::new(&program).status().expect("It didn't compile");
    } else {
        println!("That's not tungsten")
    }
    std::fs::remove_file("out.rs").ok();
    std::fs::remove_file("out.pdb").ok();
    std::fs::remove_file(&program).ok();
}
