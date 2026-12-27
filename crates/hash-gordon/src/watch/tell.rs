const EACH: usize = 3;

// WHY: a first look at a full folder must not raise a notification for every file in it
pub(super) fn passes(passed: &[String], alert: &dyn Fn(&str)) {
    if passed.len() <= EACH {
        for one in passed {
            alert(one);
        }
    } else {
        alert(&format!("CHECKED {} downloads, and none of these failed", passed.len()));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::passes;

    fn told(count: usize) -> Vec<String> {
        let heard = RefCell::new(Vec::new());
        let passed: Vec<String> = (0..count).map(|one| one.to_string()).collect();
        passes(&passed, &|text| heard.borrow_mut().push(text.to_owned()));
        heard.into_inner()
    }

    #[test]
    fn a_few_are_told_one_by_one_and_many_as_a_count() {
        assert_eq!(told(0), Vec::<String>::new());
        assert_eq!(told(3), ["0", "1", "2"]);
        assert_eq!(told(4), ["CHECKED 4 downloads, and none of these failed"]);
    }
}
